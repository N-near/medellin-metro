//! Data loading, network validation, and shortest route search.

use crate::model::{Edge, Line, Network, Route, Station};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use thiserror::Error;

const EDGE_WEIGHT: u32 = 2;

#[derive(Debug, Deserialize)]
struct RawData {
    stations: Vec<RawStation>,
    lines: HashMap<String, Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct RawStation {
    id: String,
    name: String,
    lines: Vec<String>,
}

/// Errors produced while loading, validating, or searching the metro network.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum NetworkError {
    /// The data file could not be read.
    #[error("No se pudo leer el archivo de datos: {0}")]
    Io(String),
    /// The TOML document could not be parsed.
    #[error("El archivo de datos no es válido: {0}")]
    Parse(String),
    /// A station identifier occurs more than once.
    #[error("ID de estación duplicado: {0}")]
    DuplicateStation(String),
    /// A line references an unknown station identifier.
    #[error("La línea {line} referencia una estación inexistente: {station}")]
    MissingStation { line: String, station: String },
    /// A station references an unsupported line.
    #[error("Línea no válida para la estación {station}: {line}")]
    InvalidLine { station: String, line: String },
    /// A station is missing from the line order declared in the data.
    #[error("La estación {station} no aparece en el orden de su línea {line}")]
    StationLineMismatch { station: String, line: String },
    /// A requested station name or identifier does not exist.
    #[error("No se encontró la estación: {0}")]
    StationNotFound(String),
}

impl Network {
    /// Loads and validates a network from a TOML file.
    ///
    /// # Errors
    /// Returns an error if the file cannot be read, parsed, or validated.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, NetworkError> {
        let contents =
            fs::read_to_string(path).map_err(|error| NetworkError::Io(error.to_string()))?;
        Self::from_toml_str(&contents)
    }

    /// Parses and validates a network from TOML text.
    ///
    /// # Errors
    /// Returns an error for invalid TOML, duplicate IDs, unsupported lines, or missing references.
    pub fn from_toml_str(contents: &str) -> Result<Self, NetworkError> {
        let raw: RawData =
            toml::from_str(contents).map_err(|error| NetworkError::Parse(error.to_string()))?;
        let mut id_to_index = HashMap::new();
        let mut stations = Vec::with_capacity(raw.stations.len());

        for raw_station in raw.stations {
            if id_to_index.contains_key(&raw_station.id) {
                return Err(NetworkError::DuplicateStation(raw_station.id));
            }
            let mut station_lines = Vec::with_capacity(raw_station.lines.len());
            for label in raw_station.lines {
                let line = parse_line(&label).ok_or_else(|| NetworkError::InvalidLine {
                    station: raw_station.id.clone(),
                    line: label,
                })?;
                station_lines.push(line);
            }
            id_to_index.insert(raw_station.id.clone(), stations.len());
            stations.push(Station {
                id: raw_station.id,
                name: raw_station.name,
                lines: station_lines,
            });
        }

        let mut line_stations = HashMap::new();
        for (label, ids) in raw.lines {
            let line = parse_line(&label).ok_or_else(|| NetworkError::InvalidLine {
                station: "(datos de línea)".to_owned(),
                line: label.clone(),
            })?;
            let mut ordered = Vec::with_capacity(ids.len());
            let mut seen = HashSet::new();
            for id in ids {
                let index =
                    id_to_index
                        .get(&id)
                        .copied()
                        .ok_or_else(|| NetworkError::MissingStation {
                            line: label.clone(),
                            station: id.clone(),
                        })?;
                if !seen.insert(index) {
                    return Err(NetworkError::MissingStation {
                        line: label.clone(),
                        station: id,
                    });
                }
                if !stations[index].lines.contains(&line) {
                    return Err(NetworkError::StationLineMismatch {
                        station: id,
                        line: label.clone(),
                    });
                }
                ordered.push(index);
            }
            line_stations.insert(line, ordered);
        }

        for station in &stations {
            for line in &station.lines {
                if !line_stations.get(line).is_some_and(|indexes| {
                    indexes
                        .iter()
                        .any(|index| stations[*index].id == station.id)
                }) {
                    return Err(NetworkError::StationLineMismatch {
                        station: station.id.clone(),
                        line: line.label().to_owned(),
                    });
                }
            }
        }

        let mut adjacency = vec![Vec::new(); stations.len()];
        for (line, indexes) in &line_stations {
            for pair in indexes.windows(2) {
                let first = pair[0];
                let second = pair[1];
                adjacency[first].push(Edge {
                    to: second,
                    line: *line,
                    weight: EDGE_WEIGHT,
                });
                adjacency[second].push(Edge {
                    to: first,
                    line: *line,
                    weight: EDGE_WEIGHT,
                });
            }
        }
        Ok(Self {
            stations,
            line_stations,
            adjacency,
        })
    }

    /// Finds a station by its display name or stable identifier, ignoring case.
    ///
    /// # Errors
    /// Returns `StationNotFound` when no station matches the supplied text.
    pub fn find_station(&self, query: &str) -> Result<usize, NetworkError> {
        self.stations
            .iter()
            .position(|station| {
                station.name.eq_ignore_ascii_case(query) || station.id.eq_ignore_ascii_case(query)
            })
            .ok_or_else(|| NetworkError::StationNotFound(query.to_owned()))
    }

    /// Returns the ordered stations for a line.
    ///
    /// # Errors
    /// Returns `InvalidLine` if the requested line is absent from the network.
    pub fn stations_on_line(&self, line: Line) -> Result<Vec<&Station>, NetworkError> {
        self.line_stations
            .get(&line)
            .map(|indexes| indexes.iter().map(|index| &self.stations[*index]).collect())
            .ok_or_else(|| NetworkError::InvalidLine {
                station: "(datos de línea)".to_owned(),
                line: line.label().to_owned(),
            })
    }

    /// Finds a minimum-weight route between two station queries using Dijkstra's algorithm.
    ///
    /// # Errors
    /// Returns `StationNotFound` if either endpoint cannot be resolved.
    pub fn shortest_path(&self, origin: &str, destination: &str) -> Result<Route, NetworkError> {
        let start = self.find_station(origin)?;
        let goal = self.find_station(destination)?;
        let mut distances = vec![u32::MAX; self.stations.len()];
        let mut previous = vec![None; self.stations.len()];
        let mut visited = vec![false; self.stations.len()];
        distances[start] = 0;

        for _ in 0..self.stations.len() {
            let current = (0..self.stations.len())
                .filter(|index| !visited[*index])
                .min_by_key(|index| distances[*index]);
            let Some(current) = current else { break };
            if distances[current] == u32::MAX || current == goal {
                break;
            }
            visited[current] = true;
            for edge in &self.adjacency[current] {
                let candidate = distances[current].saturating_add(edge.weight);
                if candidate < distances[edge.to] {
                    distances[edge.to] = candidate;
                    previous[edge.to] = Some((current, edge.line));
                }
            }
        }

        let mut indexes = vec![goal];
        let mut route_lines = Vec::new();
        let mut current = goal;
        while current != start {
            let Some((parent, line)) = previous[current] else {
                return Err(NetworkError::StationNotFound(destination.to_owned()));
            };
            route_lines.push(line);
            indexes.push(parent);
            current = parent;
        }
        indexes.reverse();
        route_lines.reverse();
        Ok(Route {
            stations: indexes
                .into_iter()
                .map(|index| self.stations[index].clone())
                .collect(),
            lines: route_lines,
            total_weight: distances[goal],
        })
    }
}

fn parse_line(label: &str) -> Option<Line> {
    match label {
        "A" => Some(Line::A),
        "B" => Some(Line::B),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_default_network() -> Network {
        Network::load(concat!(env!("CARGO_MANIFEST_DIR"), "/data/metro.toml"))
            .unwrap_or_else(|error| panic!("default network should load: {error}"))
    }

    #[test]
    fn bundled_data_loads_and_validates() {
        let network = load_default_network();
        assert_eq!(network.stations.len(), 26);
    }

    #[test]
    fn duplicate_station_id_returns_validation_error() {
        let data = "[[stations]]\nid='same'\nname='First'\nlines=['A']\n[[stations]]\nid='same'\nname='Second'\nlines=['A']\n[lines]\nA=['same']\n";
        assert_eq!(
            Network::from_toml_str(data).err(),
            Some(NetworkError::DuplicateStation("same".to_owned()))
        );
    }

    #[test]
    fn unknown_line_station_returns_validation_error() {
        let data = "[[stations]]\nid='known'\nname='Known'\nlines=['A']\n[lines]\nA=['missing']\n";
        assert!(matches!(
            Network::from_toml_str(data),
            Err(NetworkError::MissingStation { .. })
        ));
    }

    #[test]
    fn line_a_has_twenty_stations_in_order() {
        let network = load_default_network();
        let names: Vec<_> = network
            .stations_on_line(Line::A)
            .expect("line A exists")
            .iter()
            .map(|station| station.name.as_str())
            .collect();
        assert_eq!(names.len(), 20);
        assert_eq!(names[0], "Niquía");
        assert_eq!(names[19], "La Estrella");
    }

    #[test]
    fn line_b_has_seven_stations_in_order() {
        let network = load_default_network();
        let names: Vec<_> = network
            .stations_on_line(Line::B)
            .expect("line B exists")
            .iter()
            .map(|station| station.name.as_str())
            .collect();
        assert_eq!(names.len(), 7);
        assert_eq!(names[0], "San Antonio");
        assert_eq!(names[6], "San Javier");
    }

    #[test]
    fn route_across_line_a_visits_all_stations_in_order() {
        let network = load_default_network();
        let route = network
            .shortest_path("Niquía", "La Estrella")
            .expect("route exists");
        let expected: Vec<_> = network
            .stations_on_line(Line::A)
            .expect("line A exists")
            .iter()
            .map(|station| station.name.as_str())
            .collect();
        let actual: Vec<_> = route
            .stations
            .iter()
            .map(|station| station.name.as_str())
            .collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn same_line_route_does_not_transfer() {
        let network = load_default_network();
        let route = network
            .shortest_path("Universidad", "Hospital")
            .expect("route exists");
        assert_eq!(
            route
                .stations
                .iter()
                .map(|station| station.name.as_str())
                .collect::<Vec<_>>(),
            ["Universidad", "Hospital"]
        );
    }

    #[test]
    fn route_between_lines_passes_through_san_antonio() {
        let network = load_default_network();
        let route = network
            .shortest_path("Universidad", "San Javier")
            .expect("route exists");
        let names: Vec<_> = route
            .stations
            .iter()
            .map(|station| station.name.as_str())
            .collect();
        assert_eq!(
            names,
            [
                "Universidad",
                "Hospital",
                "Prado",
                "Parque Berrío",
                "San Antonio",
                "Cisneros",
                "Suramericana",
                "Estadio",
                "Floresta",
                "Santa Lucía",
                "San Javier"
            ]
        );
    }

    #[test]
    fn unknown_station_returns_error() {
        let network = load_default_network();
        assert!(matches!(
            network.shortest_path("Desconocida", "San Javier"),
            Err(NetworkError::StationNotFound(_))
        ));
    }

    #[test]
    fn same_origin_and_destination_returns_one_station() {
        let network = load_default_network();
        let route = network
            .shortest_path("Hospital", "Hospital")
            .expect("single station route exists");
        assert_eq!(route.stations.len(), 1);
        assert_eq!(route.total_weight, 0);
    }
}
