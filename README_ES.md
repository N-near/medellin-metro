```text
 ██████   ██████           █████                                                       █████          ████  ████   ███            
░░██████ ██████           ░░███                                                       ░░███          ░░███ ░░███  ░░░             
 ░███░█████░███   ██████  ███████   ████████   ██████     █████████████    ██████   ███████   ██████  ░███  ░███  ████  ████████  
 ░███░░███ ░███  ███░░███░░░███░   ░░███░░███ ███░░███   ░░███░░███░░███  ███░░███ ███░░███  ███░░███ ░███  ░███ ░░███ ░░███░░███ 
 ░███ ░░░  ░███ ░███████   ░███     ░███ ░░░ ░███ ░███    ░███ ░███ ░███ ░███████ ░███ ░███ ░███████  ░███  ░███  ░███  ░███ ░███ 
 ░███      ░███ ░███░░░    ░███ ███ ░███     ░███ ░███    ░███ ░███ ░███ ░███░░░  ░███ ░███ ░███░░░   ░███  ░███  ░███  ░███ ░███ 
 █████     █████░░██████   ░░█████  █████    ░░██████     █████░███ █████░░██████ ░░████████░░██████  █████ █████ █████ ████ █████
░░░░░     ░░░░░  ░░░░░░     ░░░░░  ░░░░░      ░░░░░░     ░░░░░ ░░░ ░░░░░  ░░░░░░   ░░░░░░░░  ░░░░░░  ░░░░░ ░░░░░ ░░░░░ ░░░░ ░░░░░ 
                                                                                                                                  
                                                                                                                                  
                                                                                                                                  
``` 


<p align="center">
  <img src="assets/tui2.png" alt="medellin-metro TUI" width="720">
</p>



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

Cuando se muestre una ruta, pulsa `Space` o `Enter` para iniciar el modo viaje. La franja mantiene el tren ASCII completo y alineado cuando el área visible tiene al menos 63 columnas y 9 filas; en espacios más estrechos usa el tren compacto `[===]` (o lo omite si tampoco cabe). Durante el viaje automático, la pantalla se redibuja aproximadamente a 10 fps e interpola entre los ticks enteros para suavizar el movimiento, sin cambiar los tiempos del viaje. La vía tiene wrap horizontal, el tren se queda quieto durante las paradas y llega al extremo final al completar el recorrido. Los primeros 22 % de cada tramo muestran una rampa de aceleración visual. Ajusta la velocidad con `+`/`=` y `-`/`_`, desde `0.1x` hasta `8.0x` en pasos de `0.25x`; esto no cambia los tiempos del viaje. Cada tramo dura 120 segundos y la parada en cada estación que no sea destino dura 30 segundos. Con avance automático (`t`), el tiempo real descuenta el temporizador actual. En modo manual (`Space` o `n`), una pulsación completa la parada actual y la siguiente completa el tramo de viaje. Pulsa `R` para reiniciar y `q` para elegir otro destino desde la estación actual. `Esc` sale de la TUI. La vista muestra estación actual y siguiente, línea activa, estado, tiempo restante, posición y visitas a la estación.

Los avisos se reproducen en secuencia desde `assets/audios/`: cerca del 80 % del tramo se anuncia la próxima estación y, si corresponde, las rutas integradas; al llegar suena la apertura de puertas y comienza la parada de 30 segundos. Al reanudar el viaje suena el cierre de puertas, y al llegar al destino final se reproduce el aviso de llegada. Pulsa `m` para alternar el audio. Se usa el primer reproductor disponible entre `mpv`, `pw-play`, `paplay` y `aplay`; si no hay ninguno instalado, la TUI sigue funcionando en silencio.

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
