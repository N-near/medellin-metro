//! Core station, line, route, and network data types.

use std::collections::HashMap;

/// A station in the supported metro network.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Station {
    /// Stable English identifier used by the network data.
    pub id: String,
    /// Display name shown by the CLI.
    pub name: String,
    /// Lines served by this station.
    pub lines: Vec<Line>,
}

/// A supported metro line.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Line {
    /// The north to south line from Niquía to La Estrella.
    A,
    /// The east to west line from San Antonio to San Javier.
    B,
}

impl Line {
    /// Returns the user-facing line label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
        }
    }
}

/// A validated network with line order and undirected weighted connections.
#[derive(Clone, Debug)]
pub struct Network {
    /// Stations in the order in which they appear in the data file.
    pub stations: Vec<Station>,
    /// Station indexes in travel order for each supported line.
    pub line_stations: HashMap<Line, Vec<usize>>,
    /// Adjacent stations, their line, and travel weight for each connection.
    pub adjacency: Vec<Vec<Edge>>,
}

/// A directed view of one undirected connection in the network.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Edge {
    /// Index of the connected station.
    pub to: usize,
    /// Line used by this connection.
    pub line: Line,
    /// Estimated travel time in minutes.
    pub weight: u32,
}

/// A route returned by the shortest path search.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Route {
    /// Stations visited, including both endpoints.
    pub stations: Vec<Station>,
    /// Line used by each consecutive pair of stations.
    pub lines: Vec<Line>,
    /// Estimated travel time in minutes, using two minutes per adjacent station pair.
    pub total_weight: u32,
}
