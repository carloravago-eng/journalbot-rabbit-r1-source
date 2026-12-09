//! The robot drawn as a row of rounded bars, which the look the gestures move sets the heights of.

use super::look::Look;
use super::{Piece, fraction, wave};
use crate::base::math::sine_cosine;
use crate::gfx::icon::Point;
use alloc::vec::Vec;

const COUNT: usize = 5;
const MIDDLE: usize = COUNT / 2;
// Shares of the drawing's width.
const WIDTH: f32 = 0.11;
const GAP: f32 = 0.075;
const SHIFT: f32 = 0.04;
// Shares of the drawing's height.
const BASE: f32 = 0.32;
const STRETCH: f32 = 0.1;
const TALLEST: f32 = 0.9;
const HEAD: f32 = 0.06;
const SIDE_LOW: f32 = 0.7;
const SIDE_RISE: f32 = 0.5;
const SIDE_SHUT: f32 = 0.6;
const EYE_LOW: f32 = 0.4;
const EYE_RISE: f32 = 0.6;
const EYE_WIDEST: f32 = 1.5;
const MOUTH_LOW: f32 = 0.8;
const MOUTH_RISE: f32 = 0.5;
const RIPPLE_RISE: f32 = 0.3;
const BREATH: f32 = 0.08;
const CAP_STEPS: usize = 8;
/// The most points one frame's bars take.
pub(super) const POINTS: usize = 2 * (CAP_STEPS + 1);

// Bar heights as shares of the drawing's: antennas set the outer two, eyes the next, the mouth the middle.
fn heights(look: &Look) -> [f32; COUNT] {
    let base = (BASE + STRETCH * look.stretch).max(0.0);
    // Shut eyes lower the outer bars too, so the row lies low asleep.
    let awake = SIDE_SHUT + (1.0 - SIDE_SHUT) * (look.eyes[0] + look.eyes[1]).clamp(0.0, 2.0) / 2.0;
    let side = |antenna: f32| base * awake * (SIDE_LOW + SIDE_RISE * antenna.abs().min(1.0));
    let inner = |eye: f32| base * (EYE_LOW + EYE_RISE * eye.clamp(0.0, EYE_WIDEST));
    let middle = base * (MOUTH_LOW + MOUTH_RISE * look.mouth.max(0.0));
    let mut heights =
        [side(look.antennas[0]), inner(look.eyes[0]), middle, inner(look.eyes[1]), side(look.antennas[1])];
    if look.ripple > 0.0 && look.ripple < 1.0 {
        let at = look.ripple * (COUNT as f32 + 1.0) - 1.0;
        for (number, height) in heights.iter_mut().enumerate() {
            *height += RIPPLE_RISE * (1.0 - (number as f32 - at).abs()).max(0.0);
        }
    }
    let breath = 1.0 + BREATH * wave(fraction(look.snore));
    heights.map(|height| (height * breath).min(TALLEST))
}

// A bar standing at (x, y) with round ends of the radius, its straight sides `reach` above and below the middle.
fn capsule(points: &mut Vec<Point>, (x, y): (f32, f32), radius: f32, reach: f32) {
    points.clear();
    for (side, end) in [(-1.0, -reach), (1.0, reach)] {
        for step in 0..=CAP_STEPS {
            let (sine, cosine) = sine_cosine(0.5 * step as f64 / CAP_STEPS as f64);
            let (sine, cosine) = (sine as f32, cosine as f32);
            points.push(Point { x: x + side * radius * cosine, y: y + end + side * radius * sine });
        }
    }
}

/// Hands each bar's outline to `visit`, the middle one as the tip that glows, laid out in the box `extent` spans.
pub(super) fn outlines(
    extent: (Point, Point),
    look: &Look,
    points: &mut Vec<Point>,
    mut visit: impl FnMut(Piece, &[Point]),
) {
    let (low, high) = extent;
    let (width, height) = (high.x - low.x, high.y - low.y);
    let (bar, gap) = (WIDTH * width, GAP * width);
    let span = COUNT as f32 * bar + (COUNT - 1) as f32 * gap;
    let left = low.x + (width - span) / 2.0 + SHIFT * width * (look.head.0 + look.lean / 2.0);
    let middle = (low.y + high.y) / 2.0 + HEAD * height * look.head.1;
    let radius = bar / 2.0;
    for (number, share) in heights(look).into_iter().enumerate() {
        let reach = (share * height / 2.0 - radius).max(0.0);
        let x = left + number as f32 * (bar + gap) + radius;
        capsule(points, (x, middle), radius, reach);
        visit(if number == MIDDLE { Piece::Tip } else { Piece::Body }, points);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rest_peaks_in_middle() {
        let rest = heights(&Look::REST);
        assert!(rest[MIDDLE] > rest[1] && rest[1] > rest[0], "the middle bar stands tallest at rest");
        assert_eq!(rest[0], rest[COUNT - 1], "and the row is even");
    }

    #[test]
    fn asleep_lies_low() {
        let (asleep, rest) = (heights(&Look::ASLEEP), heights(&Look::REST));
        assert!(asleep.iter().zip(rest).all(|(low, high)| *low < high), "every bar sinks asleep");
    }

    #[test]
    fn five_closed_bars() {
        let extent = (Point { x: 0.0, y: 0.0 }, Point { x: 1.0, y: 1.0 });
        let (mut points, mut tips, mut count) = (Vec::new(), 0, 0);
        outlines(extent, &Look::REST, &mut points, |piece, outline| {
            count += 1;
            tips += usize::from(piece == Piece::Tip);
            assert_eq!(outline.len(), POINTS, "each bar has both its ends");
            assert!(outline.iter().all(|point| (0.0..=1.0).contains(&point.x) && (0.0..=1.0).contains(&point.y)));
        });
        assert_eq!((count, tips), (COUNT, 1), "five bars, the middle one the tip");
    }
}
