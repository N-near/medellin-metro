# medellin-metro

Herramienta de línea de comandos en Rust para consultar estaciones y planear rutas en las líneas A y B del Metro de Medellín. Las estaciones adyacentes de cada línea se conectan en ambos sentidos, con un peso estimado de dos minutos por tramo.

## Uso

```text
cargo run -- list
cargo run -- line A
cargo run -- line B
cargo run -- route "Universidad" "San Javier"
```

Los datos de la red y el orden de las líneas están en `data/metro.toml`.

## Desarrollo

```text
cargo check
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

La versión 1 cubre las líneas A y B, incluido el transbordo en San Antonio. Cable, tranvía y BRT están fuera del alcance.
