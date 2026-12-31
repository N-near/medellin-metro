# medellin-metro

![medellin-metro TUI](assets/tui.png)

A small Rust tool for the Medellín Metro — terminal UI and CLI to list stations and plan routes on lines A and B. Adjacent stations on each line are connected in both directions, with an estimated weight of two minutes per segment.

## Usage

```text
cargo run -- list
cargo run -- line A
cargo run -- line B
cargo run -- route "Universidad" "San Javier"
```

The network data and line order are stored in `data/metro.toml`.

## Interactive TUI

Run `cargo run` or `cargo run -- tui` to open the terminal interface. Use `Tab` or `←/→` to switch between the origin and destination panels, `↑/↓` to choose a station, and `Enter` to confirm it. Press `q` or `Esc` to exit. The `list`, `line`, and `route` CLI commands remain available.

When a route is displayed, press `Space` or `Enter` to start passenger trip mode. Press `Space` or `n` to advance one station, `t` to toggle automatic advancement (one real second per simulated second), `R` to restart, and `q` to choose a new destination from the current station. `Esc` exits the TUI. The trip view shows the current and next stations, active line, status, remaining time, position, and station visits.

## Development

```text
cargo check
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Version 1 covers lines A and B, including the transfer at San Antonio. Cable, tram, and BRT services are outside its scope.

## Data and map

Station names and line order are stored in `data/metro.toml` as factual data.
The official map image is not included in this repository; see the Metro de
Medellín website for the official map.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for details.
