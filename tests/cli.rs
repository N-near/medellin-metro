//! Integration tests for the command-line interface.

use std::process::Command;

#[test]
fn route_from_universidad_to_san_javier_prints_one_transfer_to_line_b() {
    let stdout = route_output("Universidad", "San Javier");
    assert_eq!(stdout.matches("Transbordo").count(), 1);
    assert!(stdout.contains("Transbordo en San Antonio hacia línea B"));
    assert!(stdout.contains("Total: 11 estaciones, 20 minutos estimados"));
}

#[test]
fn route_from_san_javier_to_universidad_prints_one_transfer_to_line_a() {
    let stdout = route_output("San Javier", "Universidad");
    assert_eq!(stdout.matches("Transbordo").count(), 1);
    assert!(stdout.contains("Transbordo en San Antonio hacia línea A"));
}

#[test]
fn route_on_line_a_does_not_print_a_transfer_at_san_antonio() {
    let stdout = route_output("Niquía", "La Estrella");
    assert!(!stdout.contains("Transbordo"));
}

#[test]
fn same_line_route_does_not_print_a_transfer() {
    let stdout = route_output("Universidad", "Hospital");
    assert!(!stdout.contains("Transbordo"));
}

#[test]
fn route_from_san_antonio_to_itself_has_no_transfer() {
    let stdout = route_output("San Antonio", "San Antonio");
    assert!(!stdout.contains("Transbordo"));
    assert!(stdout.contains("Total: 1 estaciones, 0 minutos estimados"));
}

#[test]
fn unknown_station_exits_with_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_medellin-metro"))
        .args(["route", "Inventada", "San Javier"])
        .output()
        .expect("CLI binary should run");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("No se encontró la estación"));
}

/// Runs a route command and returns its successful UTF-8 standard output.
fn route_output(origin: &str, destination: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_medellin-metro"))
        .args(["route", origin, destination])
        .output()
        .expect("CLI binary should run");
    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("CLI output should be UTF-8")
}
