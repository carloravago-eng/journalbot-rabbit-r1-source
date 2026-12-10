//! The speaking lava lamp: three blobs of dots drift about, melt into one another and part again, swelling with
//! the voice and popping on its loud words.

use super::jelly::speech_level;
use crate::base::math::{sine_cosine, sqrt};
use core::f64::consts::TAU;

const BALLS: usize = 3;
// Each blob's path, in dots about the grid's middle: how far it reaches across and down, how fast it goes each
// way at its slowest, in radians a second, and where it starts.
const MIDDLE: (f32, f32) = (7.0, 5.0);
const REACH: (f32, f32) = (3.5, 2.0);
const PACES: [(f32, f32); BALLS] = [(0.7, 0.9), (0.7, 1.1), (0.5, 0.8)];
const STARTS: [(f32, f32); BALLS] = [(0.0, 0.0), (2.1, 1.0), (4.2, 3.0)];
// How much faster the voice moves them, at its loudest.
const VOICE_PACE: f32 = 1.6;
// Each blob's strength, which the voice swells, and the pop a loud word gives it, on a spring.
const STRENGTH: f32 = 1.4;
const SWELL: f32 = 1.2;
const LOUD: f32 = 0.6;
const POP: f32 = 5.0;
const POP_STIFFNESS: f32 = 160.0;
const POP_DAMPING: f32 = 9.0;
const FOLLOW: f32 = 12.0;
// Where the blobs' summed strength lights a dot, and half lights it.
const LIT_FIELD: f32 = 1.25;
const HALO_FIELD: f32 = 1.0;
const HALO_SHARE: f32 = 0.4;
// The longest step one frame moves it, so a slow frame never throws it.
const STEP_MOST: f32 = 0.04;

fn sine(radians: f32) -> f32 {
    sine_cosine(f64::from(radians) / TAU).0 as f32
}

/// The lamp's blobs at a moment of the speech, which the dots are drawn from.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Lamp {
    middles: [(f32, f32); BALLS],
    strength: f32,
}

impl Lamp {
    /// How much a dot at (column, row) lights: whole where the blobs together are strong, half at their rim.
    pub(super) fn share_at(&self, (column, row): (f32, f32)) -> f32 {
        let field: f32 = self
            .middles
            .iter()
            .map(|(x, y)| {
                let (dx, dy) = (column - x, row - y);
                self.strength / sqrt(dx * dx + dy * dy).max(0.01)
            })
            .sum();
        if field > LIT_FIELD {
            1.0
        } else if field > HALO_FIELD {
            HALO_SHARE
        } else {
            0.0
        }
    }
}

/// The lamp, moved on frame by frame while the robot speaks.
pub(super) struct Lava {
    seconds: f32,
    // How far along their paths the blobs have come, which the voice hurries.
    travel: f32,
    level: f32,
    was_loud: bool,
    pop: (f32, f32),
}

impl Lava {
    pub(super) const fn new() -> Lava {
        Lava { seconds: 0.0, travel: 0.0, level: 0.0, was_loud: false, pop: (0.0, 0.0) }
    }

    /// Moves the lamp on to `seconds` into the speech, at the level the voice is heard at, from 0 to 1, where one
    /// has come.
    pub(super) fn advance(&mut self, seconds: f32, voice: Option<f32>) {
        let step = (seconds - self.seconds).clamp(0.0, STEP_MOST);
        self.seconds = seconds;
        if step <= 0.0 {
            return;
        }
        let level = voice.unwrap_or_else(|| speech_level(seconds));
        self.level += (level - self.level) * (step * FOLLOW).min(1.0);
        self.travel += step * (1.0 + VOICE_PACE * self.level);
        let is_loud = level > LOUD;
        if is_loud && !self.was_loud {
            self.pop.1 += POP;
        }
        self.was_loud = is_loud;
        self.pop.1 += (-POP_STIFFNESS * self.pop.0 - POP_DAMPING * self.pop.1) * step;
        self.pop.0 += self.pop.1 * step;
    }

    pub(super) fn lamp(&self) -> Lamp {
        let middles = core::array::from_fn(|ball| {
            let ((across, down), (start_across, start_down)) = (PACES[ball], STARTS[ball]);
            (
                MIDDLE.0 + REACH.0 * sine(across * self.travel + start_across),
                MIDDLE.1 + REACH.1 * sine(down * self.travel + start_down),
            )
        });
        Lamp { middles, strength: STRENGTH + SWELL * self.level + self.pop.0.max(0.0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn lit(lamp: &Lamp) -> usize {
        let mut total = 0;
        for row in 0..11 {
            for column in 0..15 {
                total += usize::from(lamp.share_at((column as f32, row as f32)) == 1.0);
            }
        }
        total
    }

    #[test]
    fn blobs_light_their_middles() {
        let lamp = Lava::new().lamp();
        assert!(lamp.middles.iter().all(|middle| lamp.share_at(*middle) == 1.0), "each blob is lit at its middle");
        assert_eq!(lamp.share_at((-20.0, -20.0)), 0.0, "and nothing far off");
    }

    #[test]
    fn swells_and_hurries_with_the_voice() {
        let (mut quiet, mut loud) = (Lava::new(), Lava::new());
        let mut seconds = 0.0;
        while seconds < 1.0 {
            seconds += FRAME;
            quiet.advance(seconds, Some(0.0));
            loud.advance(seconds, Some(1.0));
        }
        assert!(lit(&loud.lamp()) > lit(&quiet.lamp()), "a loud voice lights more of the lamp");
        assert!(loud.travel > quiet.travel, "and moves it faster");
    }

    #[test]
    fn stays_on_the_grid() {
        let mut lava = Lava::new();
        let mut seconds = 0.0;
        while seconds < 30.0 {
            seconds += FRAME;
            lava.advance(seconds, None);
            let lamp = lava.lamp();
            assert!(lamp.middles.iter().all(|(x, y)| (0.0..=14.0).contains(x) && (0.0..=10.0).contains(y)));
        }
    }
}
