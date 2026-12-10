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
// How much more the wobbles are damped as the voice falls quiet, so the blob still wobbles through words and
// settles fast in a pause.
const SETTLE: f32 = 4.0;
const MODE_REACH: f32 = 0.32;
const MODE_MOST: f32 = 1.2;
const SPIN: f32 = 1.5;
// A loud word's kick to the wobbles and the hop it starts from the ground, no closer than a gap after the last;
// and how hard the voice keeps the edge jiggling while it lasts.
const LOUD: f32 = 0.6;
const KICK: f32 = 3.0;
const HOP: f32 = 7.0;
const HOP_GAP: f32 = 0.3;
const GROUND: f32 = 0.05;
const JIGGLE: f32 = 25.0;
const JIGGLE_PACES: [f32; MODES] = [7.0, 11.0, 13.0, 17.0];
// In dots and seconds: its size, where it rests, how it drifts, falls and lands.
const RADIUS: f32 = 1.6;
const SWELL: f32 = 2.0;
const FOLLOW: f32 = 12.0;
const HOME: (f32, f32) = (7.0, 6.3);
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
/// The voice's level is its largest sample against the loudest it has reached of late, which fades by this share
/// at every look, and is never taken as less than the floor, so a quiet voice moves the blob as a loud one does.
pub(super) const PEAK_FADE: f32 = 0.995;
pub(super) const PEAK_FLOOR: f32 = 2_000.0;
// A rhythm of its own for the voice until the speaker's level comes: phrases of words with a pause after each.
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
pub(super) fn speech_level(seconds: f32) -> f32 {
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

    /// Moves the blob on to `seconds` into the speech, at the level the voice is heard at, from 0 to 1, where
    /// one has come.
    pub(super) fn advance(&mut self, seconds: f32, voice: Option<f32>) {
        let step = (seconds - self.seconds).clamp(0.0, STEP_MOST);
        self.seconds = seconds;
        if step <= 0.0 {
            return;
        }
        let level = voice.unwrap_or_else(|| speech_level(seconds));
        self.level += (level - self.level) * (step * FOLLOW).min(1.0);
        let is_loud = level > LOUD;
        if is_loud && !self.was_loud {
            self.kicks += 1;
            let way = if self.kicks.is_multiple_of(2) { KICK } else { -KICK };
            for (number, mode) in self.modes.iter_mut().enumerate() {
                mode.1 += if number.is_multiple_of(2) { way } else { -way };
            }
            if seconds - self.last_hop > HOP_GAP && self.down.0 >= HOME.1 - GROUND {
                self.last_hop = seconds;
                self.down.1 -= HOP;
            }
        }
        self.was_loud = is_loud;
        for (number, mode) in self.modes.iter_mut().enumerate() {
            mode.1 += JIGGLE * level * sine(JIGGLE_PACES[number] * seconds) * step;
            let stiffness = MODE_STIFFNESS + number as f32 * MODE_STEP;
            let damping = MODE_DAMPING + SETTLE * (1.0 - self.level).max(0.0);
            mode.1 += (-stiffness * stiffness * mode.0 - damping * mode.1) * step;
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
            jelly.advance(seconds, None);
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
    fn follows_the_voice() {
        let (mut quiet, mut loud) = (Jelly::new(), Jelly::new());
        let (mut quiet_top, mut loud_top) = (HOME.1, HOME.1);
        let mut seconds = 0.0;
        while seconds < WORDS {
            seconds += FRAME;
            quiet.advance(seconds, Some(0.0));
            // Words on and off five times a second, as loud as the voice goes.
            loud.advance(seconds, Some(if (seconds * 5.0) % 1.0 < 0.5 { 1.0 } else { 0.0 }));
            (quiet_top, loud_top) = (quiet_top.min(quiet.down.0), loud_top.min(loud.down.0));
        }
        assert!((quiet_top - HOME.1).abs() < 1e-3, "a silent voice never makes it hop: {quiet_top}");
        assert!(loud_top < HOME.1 - 0.3, "loud words do: {loud_top}");
        assert!(loud.blob().radius > quiet.blob().radius, "and it swells with the voice");
    }

    #[test]
    fn settles_in_pauses() {
        let mut jelly = Jelly::new();
        run(&mut jelly, 0.0, PHRASE - 0.05, |_| {});
        assert!(jelly.modes.iter().all(|mode| mode.0.abs() < 0.2), "the wobbles die down: {:?}", jelly.modes);
        assert!((jelly.down.0 - HOME.1).abs() < 1e-3, "and it rests on the ground");
    }
}
