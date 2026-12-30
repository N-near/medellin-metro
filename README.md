# medellin-metro

A Rust command-line tool for listing stations and planning routes on Medellín Metro lines A and B. Adjacent stations in each configured line are connected bidirectionally, with an estimated travel weight of two minutes per segment.

## Usage

```text
cargo run -- list
cargo run -- line A
cargo run -- line B
cargo run -- route "Universidad" "San Javier"
```

The network data and line order are stored in `data/metro.toml`.

## Development

```text
cargo check
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Version 1 covers lines A and B, including the transfer at San Antonio. Cable, tram, and BRT services are outside its scope.
