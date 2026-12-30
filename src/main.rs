//! Command-line interface for listing metro stations and planning routes.

use clap::{Parser, Subcommand};
use medellin_metro::model::{Line, Network, Station};
use medellin_metro::network::NetworkError;
use medellin_metro::tui;
use std::error::Error;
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
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Abre el selector interactivo de estaciones.
    Tui,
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

/// Parses arguments and dispatches to the TUI or a command-line operation.
fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    match cli.command {
        None | Some(Command::Tui) => {
            let network = Network::load(DATA_PATH)?;
            tui::run(&network)?;
            Ok(())
        }
        Some(command) => {
            let network = Network::load(DATA_PATH)?;
            run_cli(command, &network)?;
            Ok(())
        }
    }
}

/// Executes a non-interactive command using the loaded network.
fn run_cli(command: Command, network: &Network) -> Result<(), NetworkError> {
    match command {
        Command::Tui => {}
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
                println!(
                    "{}. {} ({})",
                    position + 1,
                    station.name,
                    line_labels(station)
                );
                if position > 0 && position < route.stations.len() - 1 {
                    let incoming_line = route.lines[position - 1];
                    let outgoing_line = route.lines[position];
                    if incoming_line != outgoing_line {
                        println!(
                            "  Transbordo en {} hacia línea {}",
                            station.name,
                            outgoing_line.label()
                        );
                    }
                }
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
