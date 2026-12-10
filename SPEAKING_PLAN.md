# Speaking blob: the real voice and moods

A plan for the next step of the speaking animation in this fork of r1metal (journalbot). Read
`docs/architecture.md` and `docs/overview.md` in full first, and follow their rules: decisions and formats in
funcore, effects in impshell, one home for each concept, extend what exists before adding beside it.

## Where it stands

While the robot speaks, the dot eyes give way to a **jelly blob** (`crates/funcore/src/ui/robot/jelly.rs`, drawn
by `dots.rs` through `Moment::Speaking(Blob)`, moved by `Robot::moment_at` in `ui/robot/mod.rs`). It is a round
blob of dots on springs: loud words kick wobbles round its edge and make it hop, it drifts side to side, squashes
as it lands and settles in the pauses. It **hears the voice**: the card keeps each played block's peak with when it is
heard (`CardState::play`, `speaker_peak`), the main loop hands it to `Ui::hear_speaker` every pass, and `Jelly`
moves to it; `speech_level` is only the fallback until the first level comes. The owner wants it to follow the real voice.

## 1. The real voice

- The robot's replies are spoken by reading aloud (`domain/aloud`, `Reader::set_reply`; `docs/app/audio.md`,
  Reading aloud). The speaker's blocks are filled in funcore (`domain::aloud::reading::Lane::fill_block`), so the
  level of what plays can be measured there, as the microphone's is for its meters (`hw::sound::loudness`, the
  meters in `ui/screen/voice.rs`).
- Measure each block's level where it is filled (peak or RMS, scaled 0 to 1), keep the latest in the reading's
  state, and carry it to the interface through the report and the main loop the way every part's news travels
  (F4 and F5 in `docs/architecture.md`; the `levels` latch in `impshell/src/app/mod.rs` shows the speaker's other
  settings). The interface hands it to the robot (a `Robot` setter beside `set_activity`), and `Jelly::advance`
  takes it in place of `speech_level`. Keep `speech_level` only as the fallback while no level has come.
- What plays lags what was filled by the card's buffer; lead the level by that buffer so a hop lands on the word
  heard, not before it. The card's buffer size is in `docs/firmware/media.md`.
- Pauses come from the level itself (below a floor for a while), so the blob settles in real pauses; the end of a
  reading (the last passage played) counts as the end of a sentence.
- Battery: the measuring is a few operations a block and the screen already redraws every frame while the robot
  speaks, so nothing should cost more. Do not keep the screen moving once the voice has stopped.

## 2. Moods

Dropped: the owner chose to keep one blob that follows the real voice, with no moods.

## Order of work

1. The speaker's level: measured, carried to the robot, used by `Jelly`; tests in funcore.
2. Pauses and the end of a reading from the level.
3. Docs: `docs/app/style-guide.md` (the speaking blob).

After each step run `scripts/gates.sh` (on macOS it runs in the Lima VM) and fix what fails before going on. The
flasher's `ffmpeg_encodes_recording` test fails here only because ffmpeg is not installed in the VM. Build with
`cargo r1 build`; do not flash, the owner flashes himself. Commit after each step.
