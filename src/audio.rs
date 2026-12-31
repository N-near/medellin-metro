//! Pure audio cue planning and non-blocking playback for the passenger trip.

use crate::trip::{Trip, TripStatus};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

/// Fraction of a segment completed before announcing the next station.
pub const APPROACH_THRESHOLD: f64 = 0.8;

/// Station IDs with integrated-route announcements.
pub const INTEGRATED_STATIONS: &[&str] = &[
    "niquia",
    "bello",
    "madera",
    "acevedo",
    "tricentenario",
    "caribe",
    "hospital",
    "san_antonio",
    "exposiciones",
    "industriales",
    "poblado",
    "aguacatala",
    "ayura",
    "envigado",
    "itagui",
    "sabaneta",
    "la_estrella",
    "suramericana",
    "floresta",
    "san_javier",
];

/// Audio cues emitted by the trip transition planner.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AudioCue {
    /// Door closing announcement.
    ClosingDoors,
    /// Upcoming station announcement for a stable station ID.
    NextStation(String),
    /// Door opening announcement.
    OpeningDoors,
    /// Integrated-route announcement.
    IntegratedRoutes,
    /// Final destination announcement.
    Destination,
}

impl AudioCue {
    /// Resolves the cue to its bundled audio file.
    pub fn path(&self) -> PathBuf {
        match self {
            Self::ClosingDoors => audio_path("cerrando_puertas"),
            Self::NextStation(id) => audio_path(id),
            Self::OpeningDoors => audio_path("abriendo_puertas"),
            Self::IntegratedRoutes => audio_path("estacion_rutas_integradas"),
            Self::Destination => audio_path("has_llegado_tu_destino"),
        }
    }
}

/// Returns whether a station ID has an integrated-route announcement.
pub fn has_integrated_routes(id: &str) -> bool {
    INTEGRATED_STATIONS.contains(&id)
}

/// Builds the bundled audio path for an ID without requiring the file to exist.
pub fn audio_path(id: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("audios")
        .join(format!("{id}.mp3"))
}

/// Checks whether the audio file for an ID exists in the bundled assets.
pub fn audio_exists(id: &str) -> bool {
    audio_path(id).is_file()
}

/// Tracks trip transitions and emits each announcement once at the right point.
#[derive(Clone, Debug)]
pub struct AudioSequence {
    station_index: usize,
    previous_status: TripStatus,
    approach_played: bool,
    initialized: bool,
}

impl Default for AudioSequence {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioSequence {
    /// Creates an idle transition planner.
    pub fn new() -> Self {
        Self {
            station_index: 0,
            previous_status: TripStatus::Dwelling,
            approach_played: false,
            initialized: false,
        }
    }

    /// Observes a trip snapshot and returns newly due audio cues in playback order.
    pub fn update(&mut self, trip: &Trip) -> Vec<AudioCue> {
        let mut cues = Vec::new();
        let (position, _) = trip.station_position();
        let index = position.saturating_sub(1);
        let current_status = trip.status();
        if !self.initialized {
            self.initialized = true;
            self.station_index = index;
            self.previous_status = current_status;
            if current_status == TripStatus::Arrived {
                cues.push(AudioCue::OpeningDoors);
                if trip.current_station_id().is_some_and(has_integrated_routes) {
                    cues.push(AudioCue::IntegratedRoutes);
                }
                cues.push(AudioCue::Destination);
            }
            return cues;
        }

        if index != self.station_index {
            if self.previous_status != TripStatus::Running {
                cues.push(AudioCue::ClosingDoors);
            }
            if !self.approach_played {
                if let Some(id) = trip.current_station_id() {
                    cues.push(AudioCue::NextStation(id.to_owned()));
                }
                if trip.current_station_id().is_some_and(has_integrated_routes) {
                    cues.push(AudioCue::IntegratedRoutes);
                }
            }
            cues.push(AudioCue::OpeningDoors);
            if current_status == TripStatus::Arrived {
                cues.push(AudioCue::Destination);
            }
            self.station_index = index;
            self.approach_played = false;
        } else if self.previous_status != TripStatus::Running
            && current_status == TripStatus::Running
        {
            cues.push(AudioCue::ClosingDoors);
        }

        if current_status == TripStatus::Running
            && trip.segment_progress() >= APPROACH_THRESHOLD
            && !self.approach_played
        {
            if let Some(id) = trip.next_station_id() {
                cues.push(AudioCue::NextStation(id.to_owned()));
                if has_integrated_routes(id) {
                    cues.push(AudioCue::IntegratedRoutes);
                }
                self.approach_played = true;
            }
        }
        self.previous_status = current_status;
        cues
    }
}

/// Queues cues and plays at most one audio process at a time.
#[derive(Default)]
pub struct AudioPlayer {
    queue: VecDeque<PathBuf>,
    child: Option<Child>,
}

impl AudioPlayer {
    /// Adds existing audio files to the sequential playback queue.
    pub fn enqueue(&mut self, cues: impl IntoIterator<Item = AudioCue>) {
        self.queue.extend(
            cues.into_iter()
                .map(|cue| cue.path())
                .filter(|path| path.is_file()),
        );
    }

    /// Polls the current child and starts the next cue without waiting for playback.
    pub fn pump(&mut self) {
        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                Ok(Some(_)) | Err(_) => self.child = None,
                Ok(None) => return,
            }
        }
        while let Some(path) = self.queue.pop_front() {
            for program in ["mpv", "pw-play", "paplay", "aplay"] {
                let mut command = Command::new(program);
                if program == "mpv" {
                    command.args(["--no-video", "--really-quiet"]);
                }
                match command
                    .arg(&path)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                {
                    Ok(child) => {
                        self.child = Some(child);
                        return;
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(_) => break,
                }
            }
        }
    }

    /// Stops current playback and discards queued audio when the user mutes sound.
    pub fn stop(&mut self) {
        self.queue.clear();
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Network;

    fn route(from: &str, to: &str) -> crate::model::Route {
        Network::load(concat!(env!("CARGO_MANIFEST_DIR"), "/data/metro.toml"))
            .and_then(|network| network.shortest_path(from, to))
            .unwrap_or_else(|error| panic!("route should exist: {error}"))
    }

    #[test]
    fn integrated_route_lookup_matches_known_station_ids() {
        assert!(has_integrated_routes("san_antonio"));
        assert!(!has_integrated_routes("universidad"));
    }

    #[test]
    fn audio_path_is_safe_for_known_and_unknown_ids() {
        assert!(audio_path("niquia").ends_with("assets/audios/niquia.mp3"));
        assert!(audio_path("unknown").ends_with("assets/audios/unknown.mp3"));
        assert!(audio_exists("niquia"));
        assert!(!audio_exists("unknown"));
    }

    #[test]
    fn arrival_sequence_adds_integrated_routes_only_for_listed_stations() {
        let mut integrated = AudioSequence::new();
        let mut trip = Trip::start(&route("Cisneros", "Exposiciones"));
        integrated.update(&trip);
        trip.advance_manual();
        let mut cues = integrated.update(&trip);
        trip.advance_manual();
        cues.extend(integrated.update(&trip));
        trip.advance_manual();
        cues.extend(integrated.update(&trip));
        assert_eq!(
            cues,
            vec![
                AudioCue::ClosingDoors,
                AudioCue::NextStation("san_antonio".to_owned()),
                AudioCue::IntegratedRoutes,
                AudioCue::OpeningDoors,
                AudioCue::ClosingDoors
            ]
        );

        let mut ordinary = AudioSequence::new();
        let mut trip = Trip::start(&route("San Javier", "Santa Lucía"));
        ordinary.update(&trip);
        trip.advance_manual();
        assert_eq!(ordinary.update(&trip), vec![AudioCue::ClosingDoors]);
        trip.advance_manual();
        assert_eq!(
            ordinary.update(&trip),
            vec![
                AudioCue::NextStation("santa_lucia".to_owned()),
                AudioCue::OpeningDoors,
                AudioCue::Destination
            ]
        );
    }

    #[test]
    fn approach_threshold_emits_next_station_once_per_segment() {
        let mut trip = Trip::with_segment_duration(&route("Niquía", "Bello"), 10);
        let mut sequence = AudioSequence::new();
        assert!(sequence.update(&trip).is_empty());
        trip.tick(30);
        trip.tick(1);
        assert_eq!(sequence.update(&trip), vec![AudioCue::ClosingDoors]);
        trip.tick(7);
        assert_eq!(
            sequence.update(&trip),
            vec![
                AudioCue::NextStation("bello".to_owned()),
                AudioCue::IntegratedRoutes
            ]
        );
        trip.tick(1);
        assert!(sequence.update(&trip).is_empty());
    }
}
