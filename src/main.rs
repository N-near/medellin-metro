//! Command-line interface for listing metro stations and planning routes.

use clap::{Parser, Subcommand};
use medellin_metro::model::{Line, Network, Station};
use medellin_metro::network::NetworkError;
use std::process::ExitCode;

const DATA_PATH: &str = "data/metro.toml";

#[derive(Debug, Parser)]
#[command(
    name = "medellin-metro",
    version,
    about = "Consulta estaciones y rutas del Metro de Medellín"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Lista todas las estaciones.
    List,
    /// Muestra las estaciones de una línea en orden.
    Line { name: String },
    /// Calcula la ruta más corta entre dos estaciones.
    Route { origin: String, destination: String },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), NetworkError> {
    let cli = Cli::parse();
    let network = Network::load(DATA_PATH)?;
    match cli.command {
        Command::List => {
            for station in &network.stations {
                print_station(station);
            }
        }
        Command::Line { name } => {
            let line = parse_line(&name)?;
            for (position, station) in network.stations_on_line(line)?.iter().enumerate() {
                println!("{}. {}", position + 1, station.name);
            }
        }
        Command::Route {
            origin,
            destination,
        } => {
            let route = network.shortest_path(&origin, &destination)?;
            for (position, station) in route.stations.iter().enumerate() {
                if position > 0 {
                    let previous = &route.stations[position - 1];
                    if let Some(line) = transfer_line(previous, station) {
                        println!(
                            "  Transbordo en {} hacia línea {}",
                            previous.name,
                            line.label()
                        );
                    }
                }
                println!(
                    "{}. {} ({})",
                    position + 1,
                    station.name,
                    line_labels(station)
                );
            }
            println!(
                "Total: {} estaciones, {} minutos estimados",
                route.stations.len(),
                route.total_weight
            );
        }
    }
    Ok(())
}

fn parse_line(value: &str) -> Result<Line, NetworkError> {
    match value.to_ascii_uppercase().as_str() {
        "A" => Ok(Line::A),
        "B" => Ok(Line::B),
        _ => Err(NetworkError::InvalidLine {
            station: "(argumento CLI)".to_owned(),
            line: value.to_owned(),
        }),
    }
}

fn print_station(station: &Station) {
    println!(
        "{} — línea{} {}",
        station.name,
        if station.lines.len() == 1 { "" } else { "s" },
        line_labels(station)
    );
}

fn line_labels(station: &Station) -> String {
    station
        .lines
        .iter()
        .map(|line| line.label())
        .collect::<Vec<_>>()
        .join(", ")
}

fn transfer_line(previous: &Station, current: &Station) -> Option<Line> {
    if previous.lines.len() < 2 || current.lines.len() != 1 {
        return None;
    }
    current
        .lines
        .iter()
        .copied()
        .find(|line| previous.lines.contains(line))
}
