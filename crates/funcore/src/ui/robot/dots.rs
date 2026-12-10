//! The robot drawn as two eyes lit on a grid of dots, which the look the gestures move shapes; while it listens,
//! speaks or wakes the dots show that instead of the face.

use super::Piece;
use super::jelly::Blob;
use super::look::Look;
use crate::base::math::{atan2_turns, floor, sine_cosine, sqrt};
use crate::gfx::icon::Point;
use alloc::vec::Vec;
use core::f32::consts::FRAC_PI_2;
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
const HALO: f32 = 0.8;
const HALO_SHARE: f32 = 0.4;
const COLUMN_PACE: f32 = 1.1;
const COLUMN_STEP: f32 = 0.41;
const COLUMN_FALL: f32 = 9.0;
const COLUMN_HEIGHT: f32 = 5.0;
// Thinking: each eye a ring, its reach in dots, squashed to look round, with a gap that turns this many turns a
// second, the two eyes opposite ways; the gap and the half-lit stretch after it, in turns.
const RING: (f32, f32) = (1.1, 2.1);
const RING_SQUASH: f32 = 0.8;
const SPIN: f32 = 0.64;
const GAP: f32 = 0.175;
const GAP_FADE: f32 = 0.29;
// Searching: a comet circling the eyes, which follow it, in dots, turns a second and dots between its tail's dots.
const ORBIT: (f32, f32) = (5.8, 4.0);
const ORBIT_SPEED: f32 = 3.2;
const ORBIT_GAZE: (f32, f32) = (0.53, 0.37);
const TAIL: usize = 6;
const TAIL_STEP: f32 = 0.22;
const TAIL_HEAD: usize = 2;
const COMET_REACH: f32 = 0.65;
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
// A change between what the dots show: a ring runs out from the middle, or in from the edge when the old picture
// reached further than the new one, turning each dot it passes over from the old picture to the new; how far it
// runs in dots, how wide its front is, and how much larger the front's dots.
/// How long a change between what the dots show takes, in seconds.
pub(super) const SWAP: f32 = 0.6;
const SWAP_REACH: f32 = 9.0;
const SWAP_SQUASH: f32 = 1.3;
const SWAP_FRONT: f32 = 0.8;
const SWAP_POP: f32 = 0.35;
const STEPS: usize = 12;
/// The points of one dot's outline.
pub(super) const POINTS: usize = STEPS;

/// What the robot is doing that the dots show by time, with the seconds it has been at it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Moment {
    Waking(f32),
    Listening(f32),
    Thinking(f32),
    Searching(f32),
    // The jelly blob's shape, which its own springs move.
    Speaking(Blob),
}

/// A change of what the dots show, under way: what they showed before, which way the ring runs, and how far along
/// it is, from 0 to 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Swap {
    from: Option<Moment>,
    is_inward: bool,
    pub(super) share: f32,
}

/// A change from one picture to another, which ripples in when the old one reached further from the middle.
pub(super) fn swap(look: &Look, from: Option<Moment>, to: Option<Moment>) -> Swap {
    Swap { from, is_inward: spread(look, from) > spread(look, to), share: 0.0 }
}

// How far from the middle a picture's lit dots reach.
fn spread(look: &Look, moment: Option<Moment>) -> f32 {
    let mut most: f32 = 0.0;
    for row in 0..ROWS {
        for column in 0..COLUMNS {
            if dot_at(look, moment, column, row) != Dot::Faint {
                most = most.max(reach((column as f32, row as f32)));
            }
        }
    }
    most
}

/// Whether going from one moment to another ripples: waking runs its own ring, and a moment going on is no change.
pub(super) fn does_swap(from: Option<Moment>, to: Option<Moment>) -> bool {
    let kind = |moment: Option<Moment>| moment.map(|moment| core::mem::discriminant(&moment));
    let is_waking = |moment: Option<Moment>| matches!(moment, Some(Moment::Waking(_)));
    kind(from) != kind(to) && !is_waking(from) && !is_waking(to)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dot {
    Eye,
    Mouth,
    Voice,
    // The searching comet's head and its tail, which run past the soft edge whole.
    Comet,
    Tail,
    Rippled,
    Faint,
}

fn sine(radians: f32) -> f32 {
    sine_cosine(f64::from(radians) / TAU).0 as f32
}

// How loud the voice seems at a moment: a rhythm of its own, since the robot hears no level.
pub(super) fn loudness(seconds: f32) -> f32 {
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

// Thinking: the eyes as two rings whose gaps turn, like two small spinners.
fn spinner_at(seconds: f32, (column, row): (f32, f32)) -> Dot {
    for (number, (x, y)) in EYES.iter().enumerate() {
        let (dx, dy) = (column - x, (row - y) * RING_SQUASH);
        if !(RING.0..RING.1).contains(&sqrt(dx * dx + dy * dy)) {
            continue;
        }
        let way = if number == 0 { 1.0 } else { -1.0 };
        let turn = atan2_turns(f64::from(dx), f64::from(dy)) as f32 - way * SPIN * seconds;
        let turn = turn - floor(turn);
        return if turn < GAP {
            Dot::Faint
        } else if turn < GAP_FADE {
            Dot::Rippled
        } else {
            Dot::Eye
        };
    }
    Dot::Faint
}

// Searching: the comet, `turn` radians round its orbit, with its tail behind it.
fn comet_at(turn: f32, (column, row): (f32, f32)) -> Dot {
    for step in 0..TAIL {
        let angle = turn - step as f32 * TAIL_STEP;
        let (x, y) = (MIDDLE.0 + ORBIT.0 * sine(angle + FRAC_PI_2), MIDDLE.1 + ORBIT.1 * sine(angle));
        let (dx, dy) = (column - x, row - y);
        if dx * dx + dy * dy < COMET_REACH * COMET_REACH {
            return if step < TAIL_HEAD { Dot::Comet } else { Dot::Tail };
        }
    }
    Dot::Faint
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
        Some(Moment::Speaking(blob)) => by_share(blob.share_at(at)),
        Some(Moment::Listening(seconds)) => level_at(seconds, at),
        Some(Moment::Waking(seconds)) => wake_at(seconds, at),
        // Searching: the eyes follow the comet round them.
        Some(Moment::Searching(seconds)) => {
            let turn = ORBIT_SPEED * seconds;
            let gaze = (ORBIT_GAZE.0 * sine(turn + FRAC_PI_2), ORBIT_GAZE.1 * sine(turn));
            match face_at(&look.gaze(gaze.0, gaze.1).stretch(0.0), (column, row)) {
                Dot::Faint => comet_at(turn, at),
                dot => dot,
            }
        }
        Some(Moment::Thinking(seconds)) => spinner_at(seconds, at),
        None => face_at(look, (column, row)),
    }
}

// The dot a change under way shows, and how much larger the ring's front makes it.
fn swapped_at(look: &Look, moment: Option<Moment>, swap: Option<Swap>, (column, row): (usize, usize)) -> (Dot, f32) {
    let Some(Swap { from, is_inward, share }) = swap else {
        return (dot_at(look, moment, column, row), 1.0);
    };
    let (dx, dy) = (column as f32 - MIDDLE.0, SWAP_SQUASH * (row as f32 - MIDDLE.1));
    let distance = sqrt(dx * dx + dy * dy);
    let (front, is_passed) = if is_inward {
        let front = (1.0 - share) * SWAP_REACH;
        (front, distance > front)
    } else {
        let front = share * SWAP_REACH;
        (front, distance < front)
    };
    let shown = if is_passed { moment } else { from };
    let near = (1.0 - (distance - front).abs() / SWAP_FRONT).max(0.0);
    (dot_at(look, shown, column, row), 1.0 + SWAP_POP * near)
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
    (moment, swap): (Option<Moment>, Option<Swap>),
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
            let (dot, pop) = swapped_at(look, moment, swap, (column, row));
            let (piece, share) = match dot {
                Dot::Eye => (Piece::Tip, LIT),
                Dot::Faint => (Piece::Grid, FAINT),
                Dot::Comet => (Piece::Body, LIT),
                Dot::Tail => (Piece::Body, RIPPLED),
                _ if edge <= EDGE_GONE => (Piece::Grid, FAINT),
                Dot::Mouth | Dot::Voice => (Piece::Body, LIT * (EDGE_LEAST + (1.0 - EDGE_LEAST) * edge)),
                Dot::Rippled => (Piece::Body, RIPPLED * (EDGE_LEAST + (1.0 - EDGE_LEAST) * edge)),
            };
            circle(points, (left + column as f32 * space, top + row as f32 * space), share * pop * space);
            visit(piece, points);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::robot::jelly::Jelly;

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
            for moment in [Moment::Speaking(Jelly::new().blob()), Moment::Listening(seconds)] {
                assert_eq!(count(&Look::REST, Some(moment), Dot::Eye), 0, "no eyes in {moment:?}");
                assert!(count(&Look::REST, Some(moment), Dot::Voice) > 0, "the voice lights dots in {moment:?}");
            }
        }
        assert!((0..100).all(|step| (0.0..=1.0).contains(&loudness(step as f32 / 10.0))));
    }

    #[test]
    fn thinking_spins() {
        let spinner = |seconds| Some(Moment::Thinking(seconds));
        assert!(count(&Look::REST, spinner(0.0), Dot::Eye) > 0, "the rings show while thinking");
        let dot = |seconds, column, row| dot_at(&Look::REST, spinner(seconds), column, row);
        let has_turned = (0..ROWS).any(|row| (0..COLUMNS).any(|column| dot(0.0, column, row) != dot(0.3, column, row)));
        assert!(has_turned, "and their gaps turn");
    }

    #[test]
    fn searching_circles_the_eyes() {
        for seconds in [0.0, 0.3, 1.1] {
            let moment = Some(Moment::Searching(seconds));
            assert!(count(&Look::REST, moment, Dot::Eye) > 0, "the eyes stay while searching");
            assert!(count(&Look::REST, moment, Dot::Comet) > 0, "and the comet shows at {seconds} s");
        }
        assert_eq!(count(&Look::REST.stretch(1.0), Some(Moment::Searching(0.0)), Dot::Mouth), 0, "with no mouth");
    }

    #[test]
    fn wake_runs_out_from_middle() {
        let lit = |seconds| dot_at(&Look::REST, Some(Moment::Waking(seconds)), 7, 5) != Dot::Faint;
        assert!(lit(0.0) && !lit(WAKING), "the middle lights first and is dark again by the end");
        assert_eq!(count(&Look::REST, Some(Moment::Waking(WAKING)), Dot::Eye), 0);
    }

    #[test]
    fn swap_ripples_out_from_middle() {
        let thinking = Some(Moment::Thinking(0.0));
        for is_inward in [false, true] {
            let at = |share| swapped_at(&Look::REST, thinking, Some(Swap { from: None, is_inward, share }), (4, 5)).0;
            assert_eq!(at(0.0), dot_at(&Look::REST, None, 4, 5), "at first the old picture shows");
            assert_eq!(at(1.0), dot_at(&Look::REST, thinking, 4, 5), "and by the end the new one");
            assert_ne!(at(0.0), at(1.0), "which differ there");
        }
        let searching = Some(Moment::Searching(0.0));
        assert!(swap(&Look::REST, searching, None).is_inward, "the wide comet ripples in to the eyes");
        assert!(!swap(&Look::REST, None, searching).is_inward, "and the eyes ripple out to it");
        assert!(does_swap(None, thinking) && !does_swap(thinking, Some(Moment::Thinking(1.0))));
        assert!(!does_swap(Some(Moment::Waking(0.1)), None), "waking runs its own ring");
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
        outlines(extent, &Look::REST, (None, None), &mut Vec::new(), |_, outline| {
            dots += 1;
            assert_eq!(outline.len(), POINTS);
            assert!(outline.iter().all(|point| (0.0..=1.0).contains(&point.x) && (0.0..=1.0).contains(&point.y)));
        });
        assert_eq!(dots, COLUMNS * ROWS, "one outline for every dot of the grid");
    }
}
