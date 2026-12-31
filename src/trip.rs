//! Pure passenger trip progression over a previously calculated route.

use crate::model::{Line, Route};
use std::collections::HashMap;

/// Default time spent at each non-final station, in seconds.
pub const DEFAULT_DWELL_SECONDS: u32 = 30;

/// The passenger's current position in the trip lifecycle.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TripStatus {
    /// Travelling toward the next station.
    Running,
    /// Stopped at a station before continuing.
    Dwelling,
    /// Stopped at a station where the active line changes.
    Transfer,
    /// Reached the final station.
    Arrived,
}

/// A deterministic, terminal-independent simulation of a route.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Trip {
    stations: Vec<(String, String)>,
    lines: Vec<Line>,
    index: usize,
    status: TripStatus,
    remaining_seconds: u32,
    segment_remaining: u32,
    segment_duration: u32,
    dwell_remaining: u32,
    dwell_duration: u32,
    active_line: Option<Line>,
    visits: HashMap<String, usize>,
    pub auto: bool,
}

impl Trip {
    /// Starts a trip with a default segment duration of 120 seconds.
    pub fn start(route: &Route) -> Self {
        Self::with_segment_duration(route, 120)
    }

    /// Starts a trip with an injected segment duration for deterministic simulations.
    pub fn with_segment_duration(route: &Route, segment_duration: u32) -> Self {
        Self::with_durations(route, segment_duration, DEFAULT_DWELL_SECONDS)
    }

    /// Starts a trip with injected segment and station dwell durations.
    pub fn with_durations(route: &Route, segment_duration: u32, dwell_duration: u32) -> Self {
        // TODO: random 90..=180 s for v3.
        let duration = segment_duration.max(1);
        let dwell = dwell_duration.max(1);
        let stations: Vec<(String, String)> = route
            .stations
            .iter()
            .map(|station| (station.id.clone(), station.name.clone()))
            .collect();
        let total_segments = stations.len().saturating_sub(1);
        let mut visits = HashMap::new();
        if let Some((_, station)) = stations.first() {
            visits.insert(station.clone(), 1);
        }
        Self {
            stations,
            lines: route.lines.clone(),
            index: 0,
            status: if total_segments == 0 {
                TripStatus::Arrived
            } else {
                TripStatus::Dwelling
            },
            remaining_seconds: duration
                .saturating_add(dwell)
                .saturating_mul(total_segments as u32),
            segment_remaining: duration,
            segment_duration: duration,
            dwell_remaining: dwell,
            dwell_duration: dwell,
            active_line: route.lines.first().copied(),
            visits,
            auto: false,
        }
    }

    /// Advances simulated time and moves through every segment whose timer expires.
    pub fn tick(&mut self, seconds: u32) {
        let mut elapsed = seconds;
        while elapsed > 0 && self.status != TripStatus::Arrived {
            if matches!(self.status, TripStatus::Dwelling | TripStatus::Transfer) {
                let consumed = elapsed.min(self.dwell_remaining);
                self.dwell_remaining -= consumed;
                self.remaining_seconds = self.remaining_seconds.saturating_sub(consumed);
                elapsed -= consumed;
                if self.dwell_remaining == 0 {
                    self.status = TripStatus::Running;
                }
            } else {
                let consumed = elapsed.min(self.segment_remaining);
                self.segment_remaining -= consumed;
                self.remaining_seconds = self.remaining_seconds.saturating_sub(consumed);
                elapsed -= consumed;
                if self.segment_remaining == 0 {
                    self.advance_station();
                }
            }
        }
    }

    /// Completes the current dwell or travel segment immediately.
    pub fn advance_manual(&mut self) {
        if matches!(self.status, TripStatus::Dwelling | TripStatus::Transfer) {
            self.remaining_seconds = self.remaining_seconds.saturating_sub(self.dwell_remaining);
            self.dwell_remaining = 0;
            self.status = TripStatus::Running;
        } else if self.status == TripStatus::Running {
            self.remaining_seconds = self
                .remaining_seconds
                .saturating_sub(self.segment_remaining);
            self.segment_remaining = 0;
            self.advance_station();
        }
    }

    /// Restarts the trip at its first station and clears later visit counts.
    pub fn restart(&mut self) {
        self.index = 0;
        self.remaining_seconds = self
            .segment_duration
            .saturating_add(self.dwell_duration)
            .saturating_mul(self.stations.len().saturating_sub(1) as u32);
        self.segment_remaining = self.segment_duration;
        self.dwell_remaining = self.dwell_duration;
        self.status = if self.stations.len() <= 1 {
            TripStatus::Arrived
        } else {
            TripStatus::Dwelling
        };
        self.active_line = self.lines.first().copied();
        self.visits.clear();
        if let Some((_, station)) = self.stations.first() {
            self.visits.insert(station.clone(), 1);
        }
    }

    /// Returns the remaining duration rounded up to whole minutes.
    pub const fn remaining_minutes(&self) -> u32 {
        self.remaining_seconds.saturating_add(59) / 60
    }

    /// Returns the current station name, if the route contains one.
    pub fn current_station(&self) -> Option<&str> {
        self.stations.get(self.index).map(|(_, name)| name.as_str())
    }

    /// Returns the next station name, if the trip has not arrived.
    pub fn next_station(&self) -> Option<&str> {
        self.stations
            .get(self.index.saturating_add(1))
            .map(|(_, name)| name.as_str())
    }

    /// Reports whether the current station lies between two different line segments.
    pub fn is_transfer_here(&self) -> bool {
        self.index > 0
            && self.index < self.lines.len()
            && self.lines[self.index - 1] != self.lines[self.index]
    }

    /// Returns the number of times the named station has been visited.
    pub fn visits(&self, station: &str) -> usize {
        self.visits.get(station).copied().unwrap_or(0)
    }

    /// Returns the current trip lifecycle state.
    pub const fn status(&self) -> TripStatus {
        self.status
    }

    /// Returns the active line, when the route has at least one segment.
    pub const fn active_line(&self) -> Option<Line> {
        self.active_line
    }

    /// Returns the one-based current station number and total station count.
    pub fn station_position(&self) -> (usize, usize) {
        (self.index + 1, self.stations.len())
    }

    /// Returns the stable ID of the current station.
    pub fn current_station_id(&self) -> Option<&str> {
        self.stations.get(self.index).map(|(id, _)| id.as_str())
    }

    /// Returns the stable ID of the next station, if the trip has not arrived.
    pub fn next_station_id(&self) -> Option<&str> {
        self.stations
            .get(self.index.saturating_add(1))
            .map(|(id, _)| id.as_str())
    }

    /// Returns the completed fraction of the current segment.
    pub fn segment_progress(&self) -> f64 {
        f64::from(self.segment_duration.saturating_sub(self.segment_remaining))
            / f64::from(self.segment_duration)
    }

    /// Returns the seconds remaining in the current station dwell.
    pub const fn dwell_remaining(&self) -> u32 {
        self.dwell_remaining
    }

    fn advance_station(&mut self) {
        if self.index + 1 >= self.stations.len() {
            self.status = TripStatus::Arrived;
            return;
        }
        self.index += 1;
        let (_, station) = &self.stations[self.index];
        *self.visits.entry(station.clone()).or_insert(0) += 1;
        self.active_line = self.lines.get(self.index).copied().or(self.active_line);
        self.segment_remaining = self.segment_duration;
        self.status = if self.index + 1 == self.stations.len() {
            TripStatus::Arrived
        } else if self.is_transfer_here() {
            self.dwell_remaining = self.dwell_duration;
            TripStatus::Transfer
        } else {
            self.dwell_remaining = self.dwell_duration;
            TripStatus::Dwelling
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Network;

    fn network() -> Network {
        Network::load(concat!(env!("CARGO_MANIFEST_DIR"), "/data/metro.toml"))
            .unwrap_or_else(|error| panic!("network data should load: {error}"))
    }

    fn route(from: &str, to: &str) -> Route {
        let network = network();
        network
            .shortest_path(from, to)
            .unwrap_or_else(|error| panic!("route should exist: {error}"))
    }

    #[test]
    fn manual_advance_updates_station_and_visits() {
        let mut trip = Trip::with_segment_duration(&route("Niquía", "La Estrella"), 30);
        let initial_minutes = trip.remaining_minutes();
        assert_eq!(trip.current_station(), Some("Niquía"));
        trip.advance_manual();
        assert_eq!(trip.status(), TripStatus::Running);
        trip.advance_manual();
        assert_eq!(trip.current_station(), Some("Bello"));
        assert_eq!(trip.visits("Bello"), 1);
        assert!(trip.remaining_minutes() < initial_minutes);
    }

    #[test]
    fn tick_uses_injected_segment_duration_deterministically() {
        let mut trip = Trip::with_segment_duration(&route("Niquía", "La Estrella"), 10);
        trip.tick(30);
        assert_eq!(trip.status(), TripStatus::Running);
        trip.tick(9);
        assert_eq!(trip.current_station(), Some("Niquía"));
        trip.tick(1);
        assert_eq!(trip.current_station(), Some("Bello"));
    }

    #[test]
    fn transfer_occurs_at_san_antonio_between_lines() {
        let mut trip = Trip::start(&route("Universidad", "San Javier"));
        while trip.current_station() != Some("San Antonio") {
            trip.advance_manual();
        }
        assert!(trip.is_transfer_here());
        assert_eq!(trip.status(), TripStatus::Transfer);
    }

    #[test]
    fn same_line_route_has_no_transfer() {
        let mut trip = Trip::start(&route("Niquía", "La Estrella"));
        while trip.status() != TripStatus::Arrived {
            trip.advance_manual();
            assert!(!trip.is_transfer_here());
        }
    }

    #[test]
    fn one_station_route_arrives_without_advancing() {
        let trip = Trip::start(&route("San Antonio", "San Antonio"));
        assert_eq!(trip.status(), TripStatus::Arrived);
        assert_eq!(trip.current_station(), Some("San Antonio"));
        assert_eq!(trip.next_station(), None);
    }

    #[test]
    fn restarting_clears_progress_and_restores_origin_visit() {
        let mut trip = Trip::with_segment_duration(&route("Niquía", "Bello"), 120);
        trip.advance_manual();
        trip.advance_manual();
        assert_eq!(trip.visits("Bello"), 1);
        trip.restart();
        assert_eq!(trip.current_station(), Some("Niquía"));
        assert_eq!(trip.visits("Bello"), 0);
        assert_eq!(trip.visits("Niquía"), 1);
    }

    #[test]
    fn default_dwell_lasts_thirty_seconds_before_running() {
        let mut trip = Trip::start(&route("Niquía", "Bello"));
        assert_eq!(trip.dwell_remaining(), 30);
        trip.tick(29);
        assert_eq!(trip.status(), TripStatus::Dwelling);
        assert_eq!(trip.dwell_remaining(), 1);
        trip.tick(1);
        assert_eq!(trip.status(), TripStatus::Running);
    }

    #[test]
    fn injected_durations_control_dwell_and_segment_timers() {
        let mut trip = Trip::with_durations(&route("Niquía", "Bello"), 8, 3);
        trip.tick(3);
        assert_eq!(trip.status(), TripStatus::Running);
        trip.tick(7);
        assert_eq!(trip.current_station(), Some("Niquía"));
        trip.tick(1);
        assert_eq!(trip.current_station(), Some("Bello"));
        assert_eq!(trip.status(), TripStatus::Arrived);
    }
}
