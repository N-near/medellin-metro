//! Integration tests for the command-line interface.

use std::process::Command;

#[test]
fn route_command_prints_transfer_and_estimated_time() {
    let output = Command::new(env!("CARGO_BIN_EXE_medellin-metro"))
        .args(["route", "Universidad", "San Javier"])
        .output()
        .expect("CLI binary should run");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("CLI output should be UTF-8");
    assert!(stdout.contains("Transbordo en San Antonio hacia línea B"));
    assert!(stdout.contains("Total: 11 estaciones, 20 minutos estimados"));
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
