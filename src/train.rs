//! Pure rendering of the animated ASCII train strip used by the trip view.

use crate::trip::TripStatus;

const TRAIN_ART: &str = include_str!("../assets/train.txt");

/// Width of the bundled train art in terminal columns.
pub const TRAIN_WIDTH: u16 = 63;
/// Height of the full train strip, including its horizontal track.
pub const TRAIN_HEIGHT: u16 = 9;
const COMPACT_TRAIN: &str = "[===]";
/// Minimum visual train speed.
pub const MIN_TRAIN_SPEED: f32 = 0.1;
/// Maximum visual train speed.
pub const MAX_TRAIN_SPEED: f32 = 8.0;
/// Visual train speed adjustment applied by each key press.
pub const TRAIN_SPEED_STEP: f32 = 0.25;
const ACCELERATION_END: f64 = 0.22;
/// Default segment duration used only for subsecond visual interpolation.
pub const VISUAL_SEGMENT_SECONDS: f64 = 120.0;

/// Renders the train at a normalized route progress without accessing the terminal.
///
/// Full ASCII art is used when the area is at least 63 columns by 9 rows. Smaller
/// areas use a one-line `[===]` train when at least 5 columns and 1 row are available;
/// smaller areas return an empty vector. Progress is clamped to the route endpoints.
pub fn render_train(progress: f64, width: u16, height: u16) -> Vec<String> {
    if width == 0 || height == 0 {
        return Vec::new();
    }

    let full_width = usize::from(width);
    if width >= TRAIN_WIDTH && height >= TRAIN_HEIGHT {
        let train_width = usize::from(TRAIN_WIDTH);
        let offset = position(progress, full_width - train_width);
        let mut rows = Vec::with_capacity(usize::from(TRAIN_HEIGHT));
        for art_line in aligned_train_art() {
            let mut rendered = format!("{}{}", " ".repeat(offset), art_line);
            rendered.push_str(&" ".repeat(full_width - offset - art_line.len()));
            rows.push(rendered);
        }
        let mut track = vec!['─'; full_width];
        track[0] = '│';
        track[full_width - 1] = '│';
        rows.push(track.into_iter().collect());
        rows
    } else if width >= COMPACT_TRAIN.len() as u16 {
        let compact_width = COMPACT_TRAIN.len();
        let offset = position(progress, full_width - compact_width);
        let mut track = vec!['-'; full_width];
        for (index, character) in COMPACT_TRAIN.chars().enumerate() {
            track[offset + index] = character;
        }
        vec![track.into_iter().collect()]
    } else {
        Vec::new()
    }
}

/// Converts normalized progress to a safe horizontal offset.
fn position(progress: f64, distance: usize) -> usize {
    (progress.clamp(0.0, 1.0) * distance as f64) as usize
}

/// Renders a moving train on a horizontally wrapping track.
///
/// The train's left edge advances by one viewport width over normalized progress,
/// wrapping any portion past the right edge back to the left edge.
pub fn render_train_wrapped(progress: f64, width: u16, height: u16) -> Vec<String> {
    if width == 0 || height == 0 {
        return Vec::new();
    }
    let viewport_width = usize::from(width);
    let offset = ((progress.max(0.0) * viewport_width as f64) as usize) % viewport_width;
    let full_art_fits = width >= TRAIN_WIDTH && height >= TRAIN_HEIGHT;
    if full_art_fits {
        let mut rows: Vec<String> = aligned_train_art()
            .iter()
            .map(|line| wrap_line(line, viewport_width, offset))
            .collect();
        let mut track = vec!['─'; viewport_width];
        track[0] = '│';
        track[viewport_width - 1] = '│';
        rows.push(track.into_iter().collect());
        rows
    } else if width >= COMPACT_TRAIN.len() as u16 {
        vec![wrap_line(COMPACT_TRAIN, viewport_width, offset)]
    } else {
        Vec::new()
    }
}

/// Pads each bundled art row to the common train width for aligned rendering.
fn aligned_train_art() -> Vec<String> {
    TRAIN_ART
        .lines()
        .map(|line| format!("{line:<width$}", width = usize::from(TRAIN_WIDTH)))
        .collect()
}

/// Returns the visual speed multiplier, ramping during the first 22% of a segment.
pub fn visual_speed_factor(segment_progress: f64, train_speed: f32) -> f64 {
    let progress = segment_progress.clamp(0.0, 1.0);
    let speed = train_speed.clamp(MIN_TRAIN_SPEED, MAX_TRAIN_SPEED) as f64;
    speed * (progress / ACCELERATION_END).clamp(0.0, 1.0)
}

/// Converts trip state and segment progress into the train's visual route progress.
pub fn train_progress(status: TripStatus, segment_progress: f64, train_speed: f32) -> f64 {
    match status {
        TripStatus::Running => {
            segment_progress.clamp(0.0, 1.0) * visual_speed_factor(segment_progress, train_speed)
        }
        TripStatus::Dwelling | TripStatus::Transfer => 0.0,
        TripStatus::Arrived => 1.0,
    }
}

/// Adds fractional time since the last whole-second trip tick for smoother drawing.
pub fn interpolate_segment_progress(
    segment_progress: f64,
    fractional_seconds: f64,
    segment_duration_seconds: f64,
) -> f64 {
    if segment_duration_seconds <= 0.0 {
        return segment_progress.clamp(0.0, 1.0);
    }
    (segment_progress.clamp(0.0, 1.0)
        + fractional_seconds.clamp(0.0, 1.0) / segment_duration_seconds)
        .clamp(0.0, 1.0)
}

/// Adds a line of ASCII or Unicode characters to a fixed width with circular wrapping.
fn wrap_line(line: &str, width: usize, offset: usize) -> String {
    let mut output = vec![' '; width];
    for (index, character) in line.chars().enumerate() {
        output[(offset + index) % width] = character;
    }
    output.into_iter().collect()
}

/// Adjusts the visual speed by one step and clamps it to the supported range.
pub fn adjust_train_speed(speed: f32, increase: bool) -> f32 {
    let adjustment = if increase {
        TRAIN_SPEED_STEP
    } else {
        -TRAIN_SPEED_STEP
    };
    (speed.clamp(MIN_TRAIN_SPEED, MAX_TRAIN_SPEED) + adjustment)
        .clamp(MIN_TRAIN_SPEED, MAX_TRAIN_SPEED)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first_train_column(row: &str) -> Option<usize> {
        row.find('_')
    }

    #[test]
    fn full_train_starts_at_the_origin() {
        let rows = render_train(0.0, 100, TRAIN_HEIGHT);
        assert_eq!(rows.len(), usize::from(TRAIN_HEIGHT));
        assert_eq!(first_train_column(&rows[0]), Some(0));
        assert!(rows.iter().all(|row| row.chars().count() == 100));
    }

    #[test]
    fn full_train_fits_exactly_at_its_declared_width() {
        let rows = render_train_wrapped(0.5, TRAIN_WIDTH, TRAIN_HEIGHT);
        assert_eq!(rows.len(), usize::from(TRAIN_HEIGHT));
        assert!(rows
            .iter()
            .all(|row| row.chars().count() == usize::from(TRAIN_WIDTH)));
        assert_eq!(
            aligned_train_art().iter().map(String::len).max(),
            Some(usize::from(TRAIN_WIDTH))
        );
    }

    #[test]
    fn full_train_moves_to_the_middle_and_destination() {
        let middle = render_train(0.5, 100, TRAIN_HEIGHT);
        let destination = render_train(1.0, 100, TRAIN_HEIGHT);
        assert_eq!(first_train_column(&middle[0]), Some(18));
        assert_eq!(first_train_column(&destination[0]), Some(37));
    }

    #[test]
    fn small_area_uses_compact_train_when_it_fits() {
        assert_eq!(render_train(0.0, 5, 1), vec!["[===]".to_owned()]);
        assert_eq!(render_train(1.0, 10, 1), vec!["-----[===]".to_owned()]);
    }

    #[test]
    fn insufficient_width_or_height_returns_no_rows() {
        assert!(render_train(0.5, 0, 10).is_empty());
        assert!(render_train(0.5, 10, 0).is_empty());
        assert!(render_train(0.5, 4, 1).is_empty());
    }

    #[test]
    fn full_art_falls_back_to_compact_when_height_is_short() {
        assert_eq!(render_train(0.5, TRAIN_WIDTH, 8).len(), 1);
    }

    #[test]
    fn width_just_below_full_art_uses_compact_train() {
        let rows = render_train(0.5, TRAIN_WIDTH - 1, TRAIN_HEIGHT);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].contains(COMPACT_TRAIN));
    }

    #[test]
    fn progress_is_clamped_to_route_endpoints() {
        assert_eq!(
            render_train(-1.0, 100, TRAIN_HEIGHT)[0],
            render_train(0.0, 100, TRAIN_HEIGHT)[0]
        );
        assert_eq!(
            render_train(2.0, 100, TRAIN_HEIGHT)[0],
            render_train(1.0, 100, TRAIN_HEIGHT)[0]
        );
    }

    #[test]
    fn wrapped_train_is_visible_at_multiple_progress_points() {
        let start = render_train_wrapped(0.0, 100, TRAIN_HEIGHT);
        let middle = render_train_wrapped(0.5, 100, TRAIN_HEIGHT);
        let late = render_train_wrapped(0.9, 100, TRAIN_HEIGHT);
        let end = render_train_wrapped(1.0, 100, TRAIN_HEIGHT);
        let source_underscores = TRAIN_ART.lines().next().map_or(0, |line| {
            line.chars().filter(|character| *character == '_').count()
        });
        for frame in [&start, &middle, &late, &end] {
            assert_eq!(
                frame[0]
                    .chars()
                    .filter(|character| *character == '_')
                    .count(),
                source_underscores
            );
        }
        assert_ne!(start[0], middle[0]);
        assert_ne!(middle[0], late[0]);
        assert_eq!(start[0], end[0]);
        assert_eq!(late[0].chars().next(), Some('_'));
        assert_eq!(late[0].chars().last(), Some('_'));
    }

    #[test]
    fn wrapped_train_handles_compact_and_zero_dimensions() {
        for progress in [0.0, 0.5, 0.9, 1.0] {
            let compact = render_train_wrapped(progress, 10, 1);
            assert_eq!(compact.len(), 1);
            assert_eq!(
                compact[0]
                    .chars()
                    .filter(|character| *character == '[')
                    .count(),
                1
            );
            assert!(render_train_wrapped(progress, 0, 4).is_empty());
            assert!(render_train_wrapped(progress, 10, 0).is_empty());
        }
        let wrapped_compact = render_train_wrapped(0.9, 10, 1);
        assert_eq!(wrapped_compact[0].chars().next(), Some('='));
        assert_eq!(wrapped_compact[0].chars().last(), Some('['));
        assert!(render_train_wrapped(0.5, 4, 1).is_empty());
    }

    #[test]
    fn acceleration_ramps_then_holds_visual_cruise_speed() {
        let early = visual_speed_factor(0.1, 2.0);
        let middle = visual_speed_factor(0.5, 2.0);
        let late = visual_speed_factor(0.9, 2.0);
        assert!(early < middle);
        assert!((middle - 2.0).abs() < 0.001);
        assert!((late - 2.0).abs() < 0.001);
    }

    #[test]
    fn stopped_train_progress_is_fixed_outside_running_state() {
        assert_eq!(train_progress(TripStatus::Dwelling, 0.9, 4.0), 0.0);
        assert_eq!(train_progress(TripStatus::Transfer, 0.9, 4.0), 0.0);
        assert_eq!(train_progress(TripStatus::Arrived, 0.0, 4.0), 1.0);
    }

    #[test]
    fn higher_visual_speed_changes_the_wrapped_anchor() {
        let normal = train_progress(TripStatus::Running, 0.5, 1.0);
        let faster = train_progress(TripStatus::Running, 0.5, 2.0);
        assert_ne!(
            render_train_wrapped(normal, 100, TRAIN_HEIGHT)[0],
            render_train_wrapped(faster, 100, TRAIN_HEIGHT)[0]
        );
    }

    #[test]
    fn train_speed_adjustment_respects_limits_and_step() {
        assert_eq!(adjust_train_speed(1.0, true), 1.25);
        assert_eq!(adjust_train_speed(1.0, false), 0.75);
        assert_eq!(adjust_train_speed(MAX_TRAIN_SPEED, true), MAX_TRAIN_SPEED);
        assert_eq!(adjust_train_speed(MIN_TRAIN_SPEED, false), MIN_TRAIN_SPEED);
        assert_eq!(adjust_train_speed(0.0, false), MIN_TRAIN_SPEED);
    }

    #[test]
    fn fractional_progress_moves_between_whole_second_ticks() {
        let before = interpolate_segment_progress(0.5, 0.0, VISUAL_SEGMENT_SECONDS);
        let between = interpolate_segment_progress(0.5, 0.5, VISUAL_SEGMENT_SECONDS);
        assert!(between > before);
        assert!((between - (0.5 + 0.5 / 120.0)).abs() < 0.000_001);
    }
}
