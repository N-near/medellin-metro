//! Interactive terminal interface and terminal-independent selection state.

use crate::audio::{AudioPlayer, AudioSequence};
use crate::model::{Network, Route};
use crate::train::{
    adjust_train_speed, interpolate_segment_progress, render_train, render_train_wrapped,
    train_progress, TRAIN_HEIGHT, TRAIN_WIDTH, VISUAL_SEGMENT_SECONDS,
};
use crate::trip::{Trip, TripStatus};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line as TextLine, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::{Frame, Terminal};
use std::io;
use std::sync::Arc;

/// Identifies the station selector that currently receives keyboard input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PanelFocus {
    /// The origin station selector.
    Origin,
    /// The destination station selector.
    Destination,
}

/// Holds selectable station indexes and the last calculated route.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TuiState {
    focus: PanelFocus,
    origin_cursor: usize,
    destination_cursor: usize,
    origin: Option<usize>,
    destination: Option<usize>,
    route: Option<Route>,
    status: Option<String>,
    station_count: usize,
}

impl TuiState {
    /// Creates a selection state for the given number of network stations.
    pub fn new(station_count: usize) -> Self {
        Self {
            focus: PanelFocus::Origin,
            origin_cursor: 0,
            destination_cursor: 0,
            origin: None,
            destination: None,
            route: None,
            status: None,
            station_count,
        }
    }

    /// Returns the panel currently controlled by the arrow keys.
    pub const fn focus(&self) -> PanelFocus {
        self.focus
    }

    /// Returns the highlighted station index in the focused panel.
    pub const fn selected_index(&self) -> usize {
        match self.focus {
            PanelFocus::Origin => self.origin_cursor,
            PanelFocus::Destination => self.destination_cursor,
        }
    }

    /// Returns the highlighted station index in the origin panel.
    pub const fn origin_cursor(&self) -> usize {
        self.origin_cursor
    }

    /// Returns the highlighted station index in the destination panel.
    pub const fn destination_cursor(&self) -> usize {
        self.destination_cursor
    }

    /// Returns the confirmed origin station index, if selected.
    pub const fn origin(&self) -> Option<usize> {
        self.origin
    }

    /// Returns the confirmed destination station index, if selected.
    pub const fn destination(&self) -> Option<usize> {
        self.destination
    }

    /// Returns the calculated route, if both endpoints were confirmed successfully.
    pub fn route(&self) -> Option<&Route> {
        self.route.as_ref()
    }

    /// Returns the current status or route error message.
    pub fn status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// Switches keyboard focus to the other station selector.
    pub fn toggle_focus(&mut self) {
        self.focus = match self.focus {
            PanelFocus::Origin => PanelFocus::Destination,
            PanelFocus::Destination => PanelFocus::Origin,
        };
    }

    /// Moves the focused selector by a signed number of rows, clamped to the station list.
    pub fn move_selection(&mut self, delta: isize) {
        if self.station_count == 0 {
            return;
        }
        let cursor = match self.focus {
            PanelFocus::Origin => &mut self.origin_cursor,
            PanelFocus::Destination => &mut self.destination_cursor,
        };
        *cursor = if delta.is_negative() {
            cursor.saturating_sub(delta.unsigned_abs())
        } else {
            cursor
                .saturating_add(delta as usize)
                .min(self.station_count - 1)
        };
        self.route = None;
        self.status = None;
    }

    /// Confirms the highlighted station as an endpoint and calculates the route when possible.
    pub fn confirm_selection(&mut self, network: &Network) {
        let selected = self.selected_index();
        let Some(station) = network.stations.get(selected) else {
            self.route = None;
            self.status = Some("Selección de estación no válida".to_owned());
            return;
        };
        match self.focus {
            PanelFocus::Origin => {
                self.origin = Some(selected);
                self.status = Some(format!("Origen: {}", station.name));
            }
            PanelFocus::Destination => {
                self.destination = Some(selected);
                self.status = Some(format!("Destino: {}", station.name));
            }
        }
        self.calculate_route(network);
    }

    /// Calculates the route for confirmed endpoints and stores any network error as status.
    pub fn calculate_route(&mut self, network: &Network) {
        let (Some(origin), Some(destination)) = (self.origin, self.destination) else {
            self.route = None;
            return;
        };
        let (Some(origin_name), Some(destination_name)) = (
            network
                .stations
                .get(origin)
                .map(|station| station.name.as_str()),
            network
                .stations
                .get(destination)
                .map(|station| station.name.as_str()),
        ) else {
            self.route = None;
            self.status = Some("Selección de estación no válida".to_owned());
            return;
        };
        match network.shortest_path(origin_name, destination_name) {
            Ok(route) => {
                self.route = Some(route);
                self.status = None;
            }
            Err(error) => {
                self.route = None;
                self.status = Some(error.to_string());
            }
        }
    }

    /// Sets the current station as the next origin and returns focus to destination selection.
    fn select_next_destination(&mut self, network: &Network, station: &str) {
        if let Ok(index) = network.find_station(station) {
            self.origin = Some(index);
            self.origin_cursor = index;
            self.destination = None;
            self.destination_cursor = index;
            self.focus = PanelFocus::Destination;
            self.route = None;
            self.status = Some(format!("Origen: {station}. Selecciona un nuevo destino"));
        }
    }
}

/// Enters the alternate screen, runs the interactive selector, and restores the terminal.
///
/// # Errors
/// Returns terminal I/O errors encountered while setting up, drawing, or reading events.
pub fn run(network: &Network) -> io::Result<()> {
    let guard = TerminalGuard::enter()?;
    let previous_hook = Arc::new(std::panic::take_hook());
    let panic_hook = Arc::clone(&previous_hook);
    std::panic::set_hook(Box::new(move |panic_info| {
        restore_terminal();
        panic_hook(panic_info);
    }));

    let result = run_loop(network);
    std::panic::set_hook(Box::new(move |panic_info| previous_hook(panic_info)));
    drop(guard);
    result
}

/// Processes terminal input and redraws the interface until the user exits.
fn run_loop(network: &Network) -> io::Result<()> {
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let mut state = TuiState::new(network.stations.len());
    let mut trip: Option<Trip> = None;
    let mut train_speed = 1.0_f32;
    let mut audio_enabled = true;
    let mut audio_sequence = AudioSequence::new();
    let mut audio_player = AudioPlayer::default();
    let mut auto_elapsed = std::time::Instant::now();
    loop {
        if let Some(active) = trip.as_ref() {
            let cues = audio_sequence.update(active);
            if audio_enabled {
                audio_player.enqueue(cues);
            }
        }
        if audio_enabled {
            audio_player.pump();
        }
        let frame_progress = trip.as_ref().map_or(0.0, |active| {
            let fractional_seconds = if active.auto && active.status() == TripStatus::Running {
                std::time::Instant::now()
                    .duration_since(auto_elapsed)
                    .as_secs_f64()
                    .min(1.0)
            } else {
                0.0
            };
            interpolate_segment_progress(
                active.segment_progress(),
                fractional_seconds,
                VISUAL_SEGMENT_SECONDS,
            )
        });
        terminal.draw(|frame| {
            draw(
                frame,
                network,
                &state,
                trip.as_ref(),
                audio_enabled,
                train_speed,
                frame_progress,
            )
        })?;
        if trip
            .as_ref()
            .is_some_and(|trip| trip.auto && trip.status() != TripStatus::Arrived)
        {
            if event::poll(std::time::Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Esc => break,
                            KeyCode::Char('q') => {
                                if let Some(active) = trip.take() {
                                    if let Some(station) = active.current_station() {
                                        state.select_next_destination(network, station);
                                    }
                                }
                            }
                            KeyCode::Char('t') => {
                                if let Some(active) = trip.as_mut() {
                                    active.auto = false;
                                }
                            }
                            KeyCode::Char('m') => {
                                audio_enabled = !audio_enabled;
                                if !audio_enabled {
                                    audio_player.stop();
                                }
                            }
                            KeyCode::Char('+' | '=') => {
                                train_speed = adjust_train_speed(train_speed, true);
                            }
                            KeyCode::Char('-' | '_') => {
                                train_speed = adjust_train_speed(train_speed, false);
                            }
                            KeyCode::Char('r' | 'R') => {
                                if let Some(active) = trip.as_mut() {
                                    active.restart();
                                }
                            }
                            KeyCode::Char('n') | KeyCode::Char(' ') => {
                                if let Some(active) = trip.as_mut() {
                                    active.advance_manual();
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            let now = std::time::Instant::now();
            let seconds = now.duration_since(auto_elapsed).as_secs() as u32;
            if seconds > 0 {
                if let Some(active) = trip.as_mut() {
                    active.tick(seconds);
                }
                auto_elapsed += std::time::Duration::from_secs(seconds as u64);
            }
            continue;
        }
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Esc => break,
                KeyCode::Char('q') if trip.is_some() => {
                    if let Some(active) = trip.take() {
                        if let Some(station) = active.current_station() {
                            state.select_next_destination(network, station);
                        }
                    }
                }
                KeyCode::Char('q') => break,
                KeyCode::Char('r' | 'R') if trip.is_some() => {
                    if let Some(active) = trip.as_mut() {
                        active.restart();
                    }
                    audio_sequence = AudioSequence::new();
                }
                KeyCode::Char('m') => {
                    audio_enabled = !audio_enabled;
                    if !audio_enabled {
                        audio_player.stop();
                    }
                }
                KeyCode::Char('+' | '=') if trip.is_some() => {
                    train_speed = adjust_train_speed(train_speed, true);
                }
                KeyCode::Char('-' | '_') if trip.is_some() => {
                    train_speed = adjust_train_speed(train_speed, false);
                }
                KeyCode::Char('t') if trip.is_some() => {
                    if let Some(active) = trip.as_mut() {
                        active.auto = !active.auto;
                    }
                    auto_elapsed = std::time::Instant::now();
                }
                KeyCode::Char('n') | KeyCode::Char(' ') if trip.is_some() => {
                    if let Some(active) = trip.as_mut() {
                        active.advance_manual();
                    }
                }
                KeyCode::Tab | KeyCode::Left | KeyCode::Right => state.toggle_focus(),
                KeyCode::Up => state.move_selection(-1),
                KeyCode::Down => state.move_selection(1),
                KeyCode::Enter if trip.is_none() => {
                    if let Some(route) = state.route() {
                        trip = Some(Trip::start(route));
                        audio_sequence = AudioSequence::new();
                    } else {
                        state.confirm_selection(network);
                    }
                }
                KeyCode::Char(' ') if trip.is_none() => {
                    if let Some(route) = state.route() {
                        trip = Some(Trip::start(route));
                        audio_sequence = AudioSequence::new();
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}

/// Draws the application title, selectors, route, and keyboard status.
fn draw(
    frame: &mut Frame<'_>,
    network: &Network,
    state: &TuiState,
    trip: Option<&Trip>,
    audio_enabled: bool,
    train_speed: f32,
    frame_progress: f64,
) {
    let show_train = trip.is_some() && frame.area().height >= 19 && frame.area().width >= 5;
    let full_train = show_train && frame.area().width >= TRAIN_WIDTH && frame.area().height >= 27;
    let train_height = if full_train { TRAIN_HEIGHT } else { 1 };
    let constraints = if show_train {
        vec![
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(train_height),
            Constraint::Length(7),
            Constraint::Length(2),
        ]
    } else {
        vec![
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(7),
            Constraint::Length(2),
        ]
    };
    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(frame.area());
    let title = Paragraph::new("Medellín Metro — Líneas A y B")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(title, sections[0]);

    let selector_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(sections[1]);
    draw_station_list(
        frame,
        network,
        state,
        PanelFocus::Origin,
        "Origen",
        selector_chunks[0],
    );
    draw_station_list(
        frame,
        network,
        state,
        PanelFocus::Destination,
        "Destino",
        selector_chunks[1],
    );
    let panel_index = if show_train { 3 } else { 2 };
    let footer_index = panel_index + 1;
    if let Some(trip) = trip {
        if show_train {
            let progress = train_progress(trip.status(), frame_progress, train_speed);
            let rows = if trip.status() == TripStatus::Running {
                render_train_wrapped(progress, sections[2].width, sections[2].height)
            } else {
                render_train(progress, sections[2].width, sections[2].height)
            };
            frame.render_widget(Paragraph::new(rows.join("\n")), sections[2]);
        }
        draw_trip(frame, trip, sections[panel_index]);
    } else {
        draw_route(frame, network, state, sections[panel_index]);
    }

    let trip_status = trip.and_then(|active| {
        active
            .next_station()
            .map(|name| format!("Próxima estación: {name}"))
    });
    let footer = trip_status.as_deref().or_else(|| state.status()).unwrap_or(
        "Tab o ←/→: cambiar panel · ↑/↓: mover · Enter: confirmar/iniciar · q/Esc: salir",
    );
    let audio_label = if audio_enabled {
        "Audio: activado"
    } else {
        "Audio: silenciado"
    };
    let mut speed_label = format!("{train_speed:.2}");
    if speed_label.ends_with('0') {
        speed_label.pop();
    }
    let train_label = if trip.is_some() {
        format!(" · Tren: {speed_label}x · +/- velocidad")
    } else {
        String::new()
    };
    frame.render_widget(
        Paragraph::new(format!("{footer} · m: {audio_label}{train_label}")),
        sections[footer_index],
    );
}

/// Draws the passenger's current station, trip state, and remaining time.
fn draw_trip(frame: &mut Frame<'_>, trip: &Trip, area: ratatui::layout::Rect) {
    let (position, total) = trip.station_position();
    let status = match trip.status() {
        TripStatus::Running => "En viaje",
        TripStatus::Dwelling => "En estación",
        TripStatus::Transfer => "Transbordo",
        TripStatus::Arrived => "Llegó",
    };
    let current = trip.current_station().unwrap_or("—");
    let next = trip.next_station().unwrap_or("—");
    let line = trip.active_line().map_or("—", |line| line.label());
    let phase_remaining = if matches!(trip.status(), TripStatus::Dwelling | TripStatus::Transfer) {
        format!(" · Parada: {} s", trip.dwell_remaining())
    } else {
        String::new()
    };
    let content = format!("Actual: {current} · Siguiente: {next}\nLínea: {line} · Estado: {status}{phase_remaining} · Restante: {} min\nEstación {position}/{total} · Visitas aquí: {}\nSpace/n: avanzar · t: auto · R: reiniciar · q: selector · Esc: salir", trip.remaining_minutes(), trip.visits(current));
    frame.render_widget(
        Paragraph::new(content)
            .block(Block::default().title("Viaje").borders(Borders::ALL))
            .wrap(Wrap { trim: true }),
        area,
    );
}

/// Draws one station selector and its current cursor and confirmed endpoint.
fn draw_station_list(
    frame: &mut Frame<'_>,
    network: &Network,
    state: &TuiState,
    panel: PanelFocus,
    label: &str,
    area: ratatui::layout::Rect,
) {
    let cursor = match panel {
        PanelFocus::Origin => state.origin_cursor(),
        PanelFocus::Destination => state.destination_cursor(),
    };
    let confirmed = match panel {
        PanelFocus::Origin => state.origin(),
        PanelFocus::Destination => state.destination(),
    };
    let items: Vec<ListItem<'_>> = network
        .stations
        .iter()
        .enumerate()
        .map(|(index, station)| {
            let marker = if confirmed == Some(index) {
                "✓ "
            } else {
                "  "
            };
            ListItem::new(format!("{marker}{}", station.name))
        })
        .collect();
    let focused = state.focus() == panel;
    let border_style = if focused {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };
    let list = List::new(items)
        .block(
            Block::default()
                .title(label)
                .borders(Borders::ALL)
                .border_style(border_style),
        )
        .highlight_style(Style::default().bg(Color::Blue).fg(Color::White));
    let mut list_state = ListState::default();
    list_state.select(Some(cursor));
    frame.render_stateful_widget(list, area, &mut list_state);
}

/// Draws the calculated route with line changes highlighted.
fn draw_route(
    frame: &mut Frame<'_>,
    network: &Network,
    state: &TuiState,
    area: ratatui::layout::Rect,
) {
    let block = Block::default().title("Ruta").borders(Borders::ALL);
    let content = if let Some(route) = state.route() {
        let mut spans = Vec::new();
        for (index, station) in route.stations.iter().enumerate() {
            if index > 0 {
                spans.push(Span::raw(" → "));
            }
            if index > 0
                && index < route.lines.len()
                && route.lines[index - 1] != route.lines[index]
            {
                spans.push(Span::styled(
                    format!(
                        "[Transbordo en {} hacia {}] ",
                        station.name,
                        route.lines[index].label()
                    ),
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ));
            }
            spans.push(Span::raw(station.name.clone()));
        }
        let mut lines = vec![TextLine::from(spans)];
        lines.push(TextLine::from(format!(
            "Total: {} estaciones, {} minutos estimados",
            route.stations.len(),
            route.total_weight
        )));
        Paragraph::new(lines).block(block).wrap(Wrap { trim: true })
    } else {
        let origin_name = state
            .origin()
            .and_then(|index| network.stations.get(index))
            .map(|station| station.name.as_str());
        let destination_name = state
            .destination()
            .and_then(|index| network.stations.get(index))
            .map(|station| station.name.as_str());
        let message = match (origin_name, destination_name) {
            (Some(origin), Some(destination)) => {
                format!("Calculando ruta: {origin} → {destination}")
            }
            _ => "Selecciona el origen y el destino con Enter".to_owned(),
        };
        Paragraph::new(message)
            .block(block)
            .wrap(Wrap { trim: true })
    };
    frame.render_widget(content, area);
}

/// Restores terminal modes when the TUI exits or unwinds.
struct TerminalGuard;

impl TerminalGuard {
    /// Enables raw mode and enters the alternate screen.
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        if let Err(error) = execute!(io::stdout(), EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(error);
        }
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    /// Restores terminal settings when the guard leaves scope.
    fn drop(&mut self) {
        restore_terminal();
    }
}

/// Disables raw mode and leaves the alternate screen, ignoring cleanup errors.
fn restore_terminal() {
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen, crossterm::cursor::Show);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Line;

    fn network() -> Network {
        Network::load(concat!(env!("CARGO_MANIFEST_DIR"), "/data/metro.toml"))
            .unwrap_or_else(|error| panic!("network data should load: {error}"))
    }

    #[test]
    fn focus_switches_between_station_selectors() {
        let mut state = TuiState::new(3);
        assert_eq!(state.focus(), PanelFocus::Origin);
        state.toggle_focus();
        assert_eq!(state.focus(), PanelFocus::Destination);
    }

    #[test]
    fn movement_is_clamped_to_station_list() {
        let mut state = TuiState::new(3);
        state.move_selection(-1);
        assert_eq!(state.origin_cursor(), 0);
        state.move_selection(20);
        assert_eq!(state.origin_cursor(), 2);
    }

    #[test]
    fn confirming_both_endpoints_calculates_route() {
        let network = network();
        let mut state = TuiState::new(network.stations.len());
        state.move_selection(6);
        state.confirm_selection(&network);
        state.toggle_focus();
        state.move_selection(25);
        state.confirm_selection(&network);
        let route = state
            .route()
            .expect("confirmed endpoints should have a route");
        assert_eq!(
            route.stations.first().map(|station| station.name.as_str()),
            Some("Universidad")
        );
        assert_eq!(
            route.stations.last().map(|station| station.name.as_str()),
            Some("San Javier")
        );
    }

    #[test]
    fn confirming_same_station_returns_a_one_stop_route() {
        let network = network();
        let san_antonio = network
            .find_station("San Antonio")
            .expect("station should exist");
        let mut state = TuiState::new(network.stations.len());
        state.move_selection(san_antonio as isize);
        state.confirm_selection(&network);
        state.toggle_focus();
        state.move_selection(san_antonio as isize);
        state.confirm_selection(&network);
        assert_eq!(state.route().map(|route| route.stations.len()), Some(1));
    }

    #[test]
    fn confirmed_route_uses_network_line_transfers() {
        let network = network();
        let mut state = TuiState::new(network.stations.len());
        let origin = network
            .find_station("Universidad")
            .expect("station should exist");
        let destination = network
            .find_station("San Javier")
            .expect("station should exist");
        state.move_selection(origin as isize);
        state.confirm_selection(&network);
        state.toggle_focus();
        state.move_selection(destination as isize);
        state.confirm_selection(&network);
        let route = state.route().expect("route should be available");
        assert_eq!(
            route.lines.iter().filter(|line| **line == Line::B).count(),
            6
        );
    }

    #[test]
    fn unavailable_route_is_reported_in_state() {
        let data = "[[stations]]\nid='first'\nname='First'\nlines=['A']\n[[stations]]\nid='second'\nname='Second'\nlines=['B']\n[lines]\nA=['first']\nB=['second']\n";
        let network = Network::from_toml_str(data).expect("independent lines should be valid");
        let mut state = TuiState::new(network.stations.len());
        state.confirm_selection(&network);
        state.toggle_focus();
        state.move_selection(1);
        state.confirm_selection(&network);
        assert!(state.route().is_none());
        assert!(state.status().is_some());
    }
}
