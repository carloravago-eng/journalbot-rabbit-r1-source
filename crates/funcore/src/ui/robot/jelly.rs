//! The speaking blob: a round jelly of dots that the voice jiggles, hops and drifts about, on springs so it has
//! weight; it overshoots, wobbles and settles in the pauses.

use super::dots::loudness;
use crate::base::math::{sine_cosine, sqrt};
use core::f64::consts::TAU;

const MODES: usize = 4;
// The edge's wobbles: how many times each goes round the blob, where it starts, and how stiff it is.
const MODE_TURNS: [usize; MODES] = [2, 3, 4, 5];
const MODE_PHASES: [f32; MODES] = [0.3, 1.7, 4.1, 2.6];
const MODE_STIFFNESS: f32 = 10.0;
const MODE_STEP: f32 = 3.5;
const MODE_DAMPING: f32 = 3.2;
const MODE_REACH: f32 = 0.32;
const MODE_MOST: f32 = 1.2;
const SPIN: f32 = 1.5;
// A loud word's kick to the wobbles and the hop it starts, no closer than a gap after the last.
const LOUD: f32 = 0.78;
const KICK: f32 = 2.0;
const HOP: f32 = 4.2;
const HOP_GAP: f32 = 0.5;
// In dots and seconds: its size, where it rests, how it drifts, falls and lands.
const RADIUS: f32 = 2.5;
const SWELL: f32 = 0.7;
const FOLLOW: f32 = 12.0;
const HOME: (f32, f32) = (7.0, 5.5);
const DRIFT: [(f32, f32); 2] = [(1.5, 0.8), (0.5, 1.9)];
const PULL: f32 = 30.0;
const DRAG: f32 = 7.0;
const GRAVITY: f32 = 18.0;
const LANDING: f32 = 1.4;
const SQUASH_STIFFNESS: f32 = 140.0;
const SQUASH_DAMPING: f32 = 9.0;
const SQUASH_SHARE: f32 = 0.06;
const SQUASH_MOST: f32 = 0.22;
const SQUASH_LIFT: f32 = 0.6;
// The voice's own rhythm: phrases of words with a pause after each, since the robot hears no level.
const PHRASE: f32 = 3.0;
const WORDS: f32 = 2.2;
// The longest step one frame moves it, so a slow frame never throws it.
const STEP_MOST: f32 = 0.04;
const HALO: f32 = 0.7;
const HALO_SHARE: f32 = 0.4;

fn sine(radians: f32) -> f32 {
    sine_cosine(f64::from(radians) / TAU).0 as f32
}

// How loud the voice seems a time into the speech: words, then a pause, phrase after phrase.
fn speech_level(seconds: f32) -> f32 {
    let into = seconds % PHRASE;
    if into < WORDS { loudness(into) } else { 0.0 }
}

/// The blob's shape at a moment of the speech, which the dots are drawn from.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Blob {
    middle: (f32, f32),
    radius: f32,
    squash: f32,
    modes: [f32; MODES],
    spin: f32,
}

impl Blob {
    /// How much a dot at (column, row) lights: whole inside the wobbling edge, half just outside it, else none.
    pub(super) fn share_at(&self, (column, row): (f32, f32)) -> f32 {
        let (wide, tall) = (1.0 + self.squash, 1.0 / (1.0 + self.squash));
        let dx = (column - self.middle.0) / wide;
        let dy = (row - self.middle.1 + self.radius * (1.0 - tall) * SQUASH_LIFT) / tall;
        let distance = sqrt(dx * dx + dy * dy);
        let mut edge = self.radius;
        if distance > 0.0 {
            // The angle's multiples, turned on one at a time from the direction itself.
            let (unit_x, unit_y) = (dx / distance, dy / distance);
            let (mut turned, mut turns) = ((1.0_f32, 0.0_f32), 0);
            for (number, amount) in self.modes.iter().enumerate() {
                while turns < MODE_TURNS[number] {
                    turned = (turned.0 * unit_x - turned.1 * unit_y, turned.1 * unit_x + turned.0 * unit_y);
                    turns += 1;
                }
                let (phase_sine, phase_cosine) = sine_cosine(f64::from(MODE_PHASES[number] + self.spin) / TAU);
                edge += MODE_REACH * amount * (turned.1 * phase_cosine as f32 + turned.0 * phase_sine as f32);
            }
        }
        if distance <= edge {
            1.0
        } else if distance <= edge + HALO {
            HALO_SHARE
        } else {
            0.0
        }
    }
}

/// The blob's springs, moved on frame by frame while the robot speaks.
pub(super) struct Jelly {
    seconds: f32,
    level: f32,
    was_loud: bool,
    kicks: u32,
    last_hop: f32,
    // Each wobble's amount and speed, the place across and up and down with their speeds, and the squash.
    modes: [(f32, f32); MODES],
    across: (f32, f32),
    down: (f32, f32),
    squash: (f32, f32),
}

impl Jelly {
    pub(super) const fn new() -> Jelly {
        Jelly {
            seconds: 0.0,
            level: 0.0,
            was_loud: false,
            kicks: 0,
            last_hop: -HOP_GAP,
            modes: [(0.0, 0.0); MODES],
            across: (HOME.0, 0.0),
            down: (HOME.1, 0.0),
            squash: (0.0, 0.0),
        }
    }

    /// Moves the blob on to `seconds` into the speech.
    pub(super) fn advance(&mut self, seconds: f32) {
        let step = (seconds - self.seconds).clamp(0.0, STEP_MOST);
        self.seconds = seconds;
        if step <= 0.0 {
            return;
        }
        let level = speech_level(seconds);
        self.level += (level - self.level) * (step * FOLLOW).min(1.0);
        let is_loud = level > LOUD;
        if is_loud && !self.was_loud {
            self.kicks += 1;
            let way = if self.kicks.is_multiple_of(2) { KICK } else { -KICK };
            for (number, mode) in self.modes.iter_mut().enumerate() {
                mode.1 += if number.is_multiple_of(2) { way } else { -way };
            }
            if seconds - self.last_hop > HOP_GAP {
                self.last_hop = seconds;
                self.down.1 -= HOP;
            }
        }
        self.was_loud = is_loud;
        for (number, mode) in self.modes.iter_mut().enumerate() {
            let stiffness = MODE_STIFFNESS + number as f32 * MODE_STEP;
            mode.1 += (-stiffness * stiffness * mode.0 - MODE_DAMPING * mode.1) * step;
            mode.0 += mode.1 * step;
        }
        let target = HOME.0 + DRIFT.iter().map(|(reach, pace)| reach * sine(pace * seconds)).sum::<f32>();
        self.across.1 += (PULL * (target - self.across.0) - DRAG * self.across.1) * step;
        self.across.0 += self.across.1 * step;
        self.down.1 += GRAVITY * step;
        self.down.0 += self.down.1 * step;
        if self.down.0 > HOME.1 {
            if self.down.1 > 1.0 {
                self.squash.1 += self.down.1 * LANDING;
            }
            self.down = (HOME.1, 0.0);
        }
        self.squash.1 += (-SQUASH_STIFFNESS * self.squash.0 - SQUASH_DAMPING * self.squash.1) * step;
        self.squash.0 += self.squash.1 * step;
    }

    pub(super) fn blob(&self) -> Blob {
        Blob {
            middle: (self.across.0, self.down.0),
            radius: RADIUS + SWELL * self.level,
            squash: (self.squash.0 * SQUASH_SHARE).clamp(-SQUASH_MOST, SQUASH_MOST),
            modes: self.modes.map(|mode| mode.0.clamp(-MODE_MOST, MODE_MOST)),
            spin: SPIN * self.seconds,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn run(jelly: &mut Jelly, from: f32, to: f32, mut each: impl FnMut(&Jelly)) {
        let mut seconds = from;
        while seconds < to {
            seconds += FRAME;
            jelly.advance(seconds);
            each(jelly);
        }
    }

    #[test]
    fn round_at_rest() {
        let blob = Jelly::new().blob();
        assert_eq!(blob.share_at(HOME), 1.0, "its middle is lit");
        assert_eq!(blob.share_at((HOME.0 + RADIUS + 1.0, HOME.1)), 0.0, "and beyond its edge nothing is");
        assert_eq!(blob.share_at((HOME.0 + RADIUS + 0.3, HOME.1)), HALO_SHARE, "just outside it, half");
    }

    #[test]
    fn hops_and_stays_on_the_grid() {
        let (mut jelly, mut highest, mut is_inside) = (Jelly::new(), HOME.1, true);
        run(&mut jelly, 0.0, WORDS, |jelly| {
            highest = highest.min(jelly.down.0);
            is_inside &= (0.0..=14.0).contains(&jelly.across.0) && (0.0..=10.0).contains(&jelly.down.0);
        });
        assert!(highest < HOME.1 - 0.3, "loud words make it hop: highest {highest}");
        assert!(is_inside, "and it never leaves the grid");
    }

    #[test]
    fn settles_in_pauses() {
        let mut jelly = Jelly::new();
        run(&mut jelly, 0.0, PHRASE - 0.05, |_| {});
        assert!(jelly.modes.iter().all(|mode| mode.0.abs() < 0.2), "the wobbles die down: {:?}", jelly.modes);
        assert!((jelly.down.0 - HOME.1).abs() < 1e-3, "and it rests on the ground");
    }
}
