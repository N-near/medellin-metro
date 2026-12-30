# medellin-metro

![medellin-metro TUI](assets/tui.png)

Una pequeña herramienta en Rust para el Metro de Medellín — interfaz de terminal (TUI) y CLI para consultar estaciones y planear rutas en las líneas A y B. Las estaciones adyacentes de cada línea se conectan en ambos sentidos, con un peso estimado de dos minutos por tramo.

## Uso

```text
cargo run -- list
cargo run -- line A
cargo run -- line B
cargo run -- route "Universidad" "San Javier"
```

Los datos de la red y el orden de las líneas están en `data/metro.toml`.

## Interfaz interactiva

Ejecuta `cargo run` o `cargo run -- tui` para abrir la interfaz de terminal. Usa `Tab` o `←/→` para cambiar entre los paneles de origen y destino, `↑/↓` para elegir estación y `Enter` para confirmarla. Pulsa `q` o `Esc` para salir. Los comandos CLI `list`, `line` y `route` siguen disponibles.

## Desarrollo

```text
cargo check
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

La versión 1 cubre las líneas A y B, incluido el transbordo en San Antonio. Cable, tranvía y BRT están fuera del alcance.

## Datos y mapa

Los nombres de estaciones y el orden de las líneas están en `data/metro.toml` como datos factuales.
El mapa oficial no se incluye en este repositorio; consulta la web de Metro de Medellín para el mapa oficial.

## Licencia

Licenciado bajo Apache License, Version 2.0. Ver [LICENSE](LICENSE) para más detalles.
