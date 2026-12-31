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

When a route is displayed, press `Space` or `Enter` to start passenger trip mode. The train strip keeps the full aligned ASCII train when the viewport is at least 63 columns wide and 9 rows high; narrower views use the compact `[===]` train (or omit it if even that does not fit). During automatic travel, the display redraws at about 10 fps and interpolates between whole-second trip ticks for smoother motion; trip timing remains unchanged. The track wraps horizontally, stays fixed during station stops, and reaches the endpoint on arrival. The first 22% of each segment has a visual acceleration ramp. Adjust visual speed with `+`/`=` and `-`/`_` from `0.1x` to `8.0x` in `0.25x` steps; this does not change trip timing. Segments take 120 seconds and each non-final station stop takes 30 seconds. With automatic advancement (`t`), real elapsed seconds advance the current timer. With manual advancement (`Space` or `n`), the first press completes the current station stop and the next completes the travel segment. Press `R` to restart, and `q` to choose a new destination from the current station. `Esc` exits the TUI. The trip view shows the current and next stations, active line, status, remaining time, position, and station visits.

Trip announcements play in sequence from `assets/audios/`: at about 80% of a segment, the next station is announced, followed by integrated-route information when available; on arrival the doors-open announcement plays, then the 30-second stop begins. Doors-close plays when travel resumes, and the destination announcement plays on arrival at the final station. Press `m` to toggle audio. Playback uses the first available player among `mpv`, `pw-play`, `paplay`, and `aplay`; if none is installed, the TUI continues silently.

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
