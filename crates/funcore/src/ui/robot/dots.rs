//! The robot drawn as two eyes lit on a grid of dots, which the look the gestures move shapes; while it listens,
//! speaks or wakes the dots show that instead of the face.

use super::Piece;
use super::look::Look;
use crate::base::math::{sine_cosine, sqrt};
use crate::gfx::icon::Point;
use alloc::vec::Vec;
use core::f64::consts::TAU;

const COLUMNS: usize = 15;
const ROWS: usize = 11;
// In dots, from the grid's top left one.
const EYES: [(f32, f32); 2] = [(4.5, 5.0), (9.5, 5.0)];
const EYE_WIDTH: f32 = 1.6;
const EYE_HEIGHT: f32 = 2.6;
const EYE_WIDEST: f32 = 1.4;
const SHUT: f32 = 0.6;
const LID_REACH: f32 = 2.0;
const SMILE_BEND: f32 = 1.5;
const HAPPY: f32 = 0.5;
const ARC_THICKNESS: f32 = 0.6;
const GAZE: f32 = 1.5;
const HEAD: f32 = 2.0;
const LEAN: f32 = 1.0;
const MOUTH_ROW: usize = 8;
const MOUTH_REACH: usize = 1;
const MOUTH_DEPTH: f32 = 1.5;
const SPEAKING: f32 = 0.1;
const RIPPLE_SLANT: f32 = 0.3;
const RIPPLE_REACH: f32 = 0.8;
const RIPPLE_LEAD: f32 = 3.0;
// What the dots show in place of the face or around it, in dots and seconds.
const MIDDLE: (f32, f32) = (7.0, 5.0);
const SQUASH: f32 = 1.3;
const CORE: f32 = 1.2;
const CORE_SWELL: f32 = 2.2;
const HALO: f32 = 0.8;
const HALO_SHARE: f32 = 0.4;
const WAVE_END: f32 = 8.0;
const WAVE_HEIGHT: f32 = 3.2;
const WAVE_NUMBER: f32 = 0.95;
const WAVE_SPEED: f32 = 9.0;
const WAVE_THICKNESS: f32 = 0.9;
const WAVE_FAINT: f32 = 0.35;
const COLUMN_PACE: f32 = 1.1;
const COLUMN_STEP: f32 = 0.41;
const COLUMN_FALL: f32 = 9.0;
const COLUMN_HEIGHT: f32 = 5.0;
const GLANCE: f32 = 0.8;
const GLANCE_SPEED: f32 = 1.3;
const LOOK_UP: f32 = -1.07;
const THINKING_OPEN: f32 = 0.75;
const SCAN_SPEED: f32 = 7.0;
const WAKE_SPEED: f32 = 7.0;
const WAKE_FRONT: f32 = 0.5;
const WAKE_TAIL: f32 = 1.2;
/// How long the wake's sweep runs, in seconds.
pub(super) const WAKING: f32 = 1.2;
const LIT_FROM: f32 = 0.6;
const HALF_FROM: f32 = 0.25;
// Radii as shares of the space between dots.
const LIT: f32 = 0.38;
const FAINT: f32 = 0.17;
const RIPPLED: f32 = 0.25;
// The soft oval edge every dot but the eyes' shrinks toward, so no animation shows the grid's straight sides:
// its half widths in dots, how far in the shrinking begins, and the smallest share of its size a dot keeps.
const EDGE: (f32, f32) = (7.2, 5.2);
const EDGE_SOFTNESS: f32 = 0.35;
const EDGE_LEAST: f32 = 0.35;
const EDGE_GONE: f32 = 0.05;
const STEPS: usize = 12;
/// The points of one dot's outline.
pub(super) const POINTS: usize = STEPS;

/// What the robot is doing that the dots show by time, with the seconds it has been at it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Moment {
    Waking(f32),
    Listening(f32),
    Thinking(f32),
    Speaking(f32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dot {
    Eye,
    Mouth,
    Voice,
    Rippled,
    Faint,
}

fn sine(radians: f32) -> f32 {
    sine_cosine(f64::from(radians) / TAU).0 as f32
}

// How loud the voice seems at a moment: a rhythm of its own, since the robot hears no level.
fn loudness(seconds: f32) -> f32 {
    (0.55 + 0.45 * sine(9.0 * seconds) * sine(3.7 * seconds) + 0.2 * sine(17.0 * seconds)).abs().min(1.0)
}

fn by_share(share: f32) -> Dot {
    if share > LIT_FROM {
        Dot::Voice
    } else if share > HALF_FROM {
        Dot::Rippled
    } else {
        Dot::Faint
    }
}

fn reach((column, row): (f32, f32)) -> f32 {
    let (dx, dy) = (column - MIDDLE.0, row - MIDDLE.1);
    sqrt(dx * dx + SQUASH * dy * dy)
}

// Where the eyes stand: their gaze, the head's shift and its lean move them.
fn eye_middles(look: &Look) -> [(f32, f32); 2] {
    let x = GAZE * look.gaze.0 + HEAD * look.head.0 + LEAN * look.lean;
    let y = GAZE * look.gaze.1 + HEAD * look.head.1;
    EYES.map(|(column, row)| (column + x, row + y))
}

fn is_eye(look: &Look, open: f32, (column, row): (f32, f32), (x, y): (f32, f32)) -> bool {
    let (dx, dy) = (column - x, row - y);
    if look.smile >= HAPPY {
        let arc = -SMILE_BEND * (1.0 - dx * dx / (LID_REACH * LID_REACH));
        return dx.abs() <= LID_REACH && (dy - arc).abs() < ARC_THICKNESS;
    }
    let height = EYE_HEIGHT * open.clamp(0.0, EYE_WIDEST);
    if height < SHUT {
        let bend = SMILE_BEND * look.smile * (1.0 - dx * dx / (LID_REACH * LID_REACH));
        return dx.abs() <= LID_REACH && (dy + bend).abs() < ARC_THICKNESS;
    }
    let width = EYE_WIDTH * open.max(1.0);
    let (u, v) = (dx / width, dy / height);
    u * u + v * v <= 1.0
}

fn face_at(look: &Look, (column, row): (usize, usize)) -> Dot {
    let at = (column as f32, row as f32);
    let middles = eye_middles(look);
    if middles.into_iter().zip(look.eyes).any(|(middle, open)| is_eye(look, open, at, middle)) {
        return Dot::Eye;
    }
    let depth = (MOUTH_DEPTH * look.mouth.max(0.0)) as usize;
    let is_mouth = look.stretch > SPEAKING
        && column.abs_diff(COLUMNS / 2) <= MOUTH_REACH
        && (MOUTH_ROW..=MOUTH_ROW + depth).contains(&row);
    if is_mouth {
        return Dot::Mouth;
    }
    if look.ripple > 0.0 && look.ripple < 1.0 && is_swept(look.ripple * (COLUMNS as f32 + 2.0 * RIPPLE_LEAD), at) {
        return Dot::Rippled;
    }
    Dot::Faint
}

// Whether a sweep that has come `travel` dots across the grid, slanted, passes over a dot.
fn is_swept(travel: f32, (column, row): (f32, f32)) -> bool {
    (column + RIPPLE_SLANT * row - (travel - RIPPLE_LEAD)).abs() < RIPPLE_REACH
}

// Speaking: a bloom that swells with the voice in the middle and a wave running out of it both ways.
fn voice_at(seconds: f32, (column, row): (f32, f32)) -> Dot {
    let level = loudness(seconds);
    let dx = column - MIDDLE.0;
    let (distance, core) = (reach((column, row)), CORE + CORE_SWELL * level);
    if distance <= core {
        return Dot::Voice;
    }
    let mut share: f32 = if distance <= core + HALO { HALO_SHARE } else { 0.0 };
    if dx.abs() > core {
        let fade = (1.0 - (dx.abs() - core) / (WAVE_END - core)).max(0.0);
        let phase = WAVE_NUMBER * dx - dx.signum() * WAVE_SPEED * seconds;
        let line = MIDDLE.1 + WAVE_HEIGHT * level * fade * sine(phase);
        let near = (1.0 - (row - line).abs() / WAVE_THICKNESS).max(0.0);
        share = share.max(near * (WAVE_FAINT + (1.0 - WAVE_FAINT) * fade));
    }
    by_share(share)
}

// Listening: columns rise and fall about the middle row, tallest in the middle.
fn level_at(seconds: f32, (column, row): (f32, f32)) -> Dot {
    let (dx, dy) = ((column - MIDDLE.0).abs(), (row - MIDDLE.1).abs());
    let height = loudness(COLUMN_PACE * seconds + COLUMN_STEP * column) * (1.0 - dx / COLUMN_FALL) * COLUMN_HEIGHT;
    let share = if dy <= height {
        1.0
    } else if dy <= height + HALO {
        HALO_SHARE
    } else {
        0.0
    };
    by_share(share)
}

// Waking: a ring of light runs out from the middle.
fn wake_at(seconds: f32, at: (f32, f32)) -> Dot {
    let (distance, front) = (reach(at), WAKE_SPEED * seconds);
    let is_on = distance < front + WAKE_FRONT && distance > front - WAKE_TAIL;
    by_share(if is_on { (1.0 - (distance - front).abs() / WAKE_TAIL).max(0.0) } else { 0.0 })
}

fn dot_at(look: &Look, moment: Option<Moment>, column: usize, row: usize) -> Dot {
    let at = (column as f32, row as f32);
    match moment {
        Some(Moment::Speaking(seconds)) => voice_at(seconds, at),
        Some(Moment::Listening(seconds)) => level_at(seconds, at),
        Some(Moment::Waking(seconds)) => wake_at(seconds, at),
        // Thinking: the eyes look up and about while a sweep runs over the grid.
        Some(Moment::Thinking(seconds)) => {
            let thinking = look.gaze(GLANCE * sine(GLANCE_SPEED * seconds), LOOK_UP).eyes(THINKING_OPEN, THINKING_OPEN);
            let is_swept = is_swept((SCAN_SPEED * seconds) % (COLUMNS as f32 + 2.0 * RIPPLE_LEAD), at);
            match face_at(&thinking, (column, row)) {
                Dot::Faint if is_swept => Dot::Rippled,
                dot => dot,
            }
        }
        None => face_at(look, (column, row)),
    }
}

// How much of its size a dot keeps at its place in the grid: whole inside the oval's soft edge, none beyond it.
fn edge_share(column: usize, row: usize) -> f32 {
    let (dx, dy) = ((column as f32 - MIDDLE.0) / EDGE.0, (row as f32 - MIDDLE.1) / EDGE.1);
    ((1.0 - sqrt(dx * dx + dy * dy)) / EDGE_SOFTNESS).clamp(0.0, 1.0)
}

fn circle(points: &mut Vec<Point>, (x, y): (f32, f32), radius: f32) {
    points.clear();
    for step in 0..STEPS {
        let (sine, cosine) = sine_cosine(step as f64 / STEPS as f64);
        points.push(Point { x: x + radius * cosine as f32, y: y + radius * sine as f32 });
    }
}

/// Hands each dot's outline to `visit`: the eyes as the tip that glows, the faint grid behind them as the ground.
pub(super) fn outlines(
    extent: (Point, Point),
    look: &Look,
    moment: Option<Moment>,
    points: &mut Vec<Point>,
    mut visit: impl FnMut(Piece, &[Point]),
) {
    let (low, high) = extent;
    let (width, height) = (high.x - low.x, high.y - low.y);
    let space = (width / COLUMNS as f32).min(height / ROWS as f32);
    let left = low.x + (width - (COLUMNS - 1) as f32 * space) / 2.0;
    let top = low.y + (height - (ROWS - 1) as f32 * space) / 2.0;
    for row in 0..ROWS {
        for column in 0..COLUMNS {
            let edge = edge_share(column, row);
            let (piece, share) = match dot_at(look, moment, column, row) {
                Dot::Eye => (Piece::Tip, LIT),
                Dot::Faint => (Piece::Grid, FAINT),
                _ if edge <= EDGE_GONE => (Piece::Grid, FAINT),
                Dot::Mouth | Dot::Voice => (Piece::Body, LIT * (EDGE_LEAST + (1.0 - EDGE_LEAST) * edge)),
                Dot::Rippled => (Piece::Body, RIPPLED * (EDGE_LEAST + (1.0 - EDGE_LEAST) * edge)),
            };
            circle(points, (left + column as f32 * space, top + row as f32 * space), share * space);
            visit(piece, points);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(look: &Look, moment: Option<Moment>, dot: Dot) -> usize {
        let mut total = 0;
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                total += usize::from(dot_at(look, moment, column, row) == dot);
            }
        }
        total
    }

    #[test]
    fn eyes_open_at_rest_and_shut_asleep() {
        let (open, shut) = (count(&Look::REST, None, Dot::Eye), count(&Look::ASLEEP, None, Dot::Eye));
        assert!(open > shut && shut > 0, "open eyes light more dots than shut ones: {open} and {shut}");
        assert_eq!(count(&Look::REST, None, Dot::Mouth), 0, "no mouth while quiet");
    }

    #[test]
    fn voice_hides_face() {
        for seconds in [0.0, 0.4, 1.3, 7.9] {
            for moment in [Moment::Speaking(seconds), Moment::Listening(seconds)] {
                assert_eq!(count(&Look::REST, Some(moment), Dot::Eye), 0, "no eyes in {moment:?}");
                assert!(count(&Look::REST, Some(moment), Dot::Voice) > 0, "the voice lights dots in {moment:?}");
            }
        }
        assert!((0..100).all(|step| (0.0..=1.0).contains(&loudness(step as f32 / 10.0))));
    }

    #[test]
    fn thinking_looks_up() {
        let thinking = count(&Look::REST, Some(Moment::Thinking(0.0)), Dot::Eye);
        assert!(thinking > 0, "the eyes stay while thinking");
        let top = |moment| {
            (0..ROWS).find(|&row| (0..COLUMNS).any(|column| dot_at(&Look::REST, moment, column, row) == Dot::Eye))
        };
        assert!(top(Some(Moment::Thinking(0.0))) < top(None), "and look up");
    }

    #[test]
    fn wake_runs_out_from_middle() {
        let lit = |seconds| dot_at(&Look::REST, Some(Moment::Waking(seconds)), 7, 5) != Dot::Faint;
        assert!(lit(0.0) && !lit(WAKING), "the middle lights first and is dark again by the end");
        assert_eq!(count(&Look::REST, Some(Moment::Waking(WAKING)), Dot::Eye), 0);
    }

    #[test]
    fn edge_is_soft_and_round() {
        assert_eq!(edge_share(7, 5), 1.0, "the middle keeps its whole size");
        assert_eq!([edge_share(0, 0), edge_share(14, 10)], [0.0, 0.0], "the grid's corners show nothing");
        assert!(edge_share(0, 5) < edge_share(3, 5) && edge_share(3, 5) <= 1.0, "dots shrink toward the sides");
    }

    #[test]
    fn eyes_follow_gaze() {
        let middle = |look: &Look| eye_middles(look)[0].0;
        assert!(middle(&Look::REST.gaze(1.0, 0.0)) > middle(&Look::REST), "a gaze right moves the eyes right");
    }

    #[test]
    fn every_dot_drawn_inside() {
        let extent = (Point { x: 0.0, y: 0.0 }, Point { x: 1.0, y: 1.0 });
        let mut dots = 0;
        outlines(extent, &Look::REST, None, &mut Vec::new(), |_, outline| {
            dots += 1;
            assert_eq!(outline.len(), POINTS);
            assert!(outline.iter().all(|point| (0.0..=1.0).contains(&point.x) && (0.0..=1.0).contains(&point.y)));
        });
        assert_eq!(dots, COLUMNS * ROWS, "one outline for every dot of the grid");
    }
}
