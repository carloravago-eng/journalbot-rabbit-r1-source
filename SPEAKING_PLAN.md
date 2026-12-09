# Speaking blob: the real voice and moods

A plan for the next step of the speaking animation in this fork of r1metal (journalbot). Read
`docs/architecture.md` and `docs/overview.md` in full first, and follow their rules: decisions and formats in
funcore, effects in impshell, one home for each concept, extend what exists before adding beside it.

## Where it stands

While the robot speaks, the dot eyes give way to a **jelly blob** (`crates/funcore/src/ui/robot/jelly.rs`, drawn
by `dots.rs` through `Moment::Speaking(Blob)`, moved by `Robot::moment_at` in `ui/robot/mod.rs`). It is a round
blob of dots on springs: loud words kick wobbles round its edge and make it hop, it drifts side to side, squashes
as it lands and settles in the pauses. Today it **does not hear the voice**: `speech_level` makes up a rhythm of
phrases and pauses from the time alone. The owner wants it to follow the real voice and to show the reply's mood.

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

Five moods change how the blob moves: **cheerful** (the default), **calm**, **excited**, **gentle** (for sorry or
sad news) and **curious** (asking something). Each is a set of numbers for `Jelly`: size, hop strength, jiggle
strength, drift reach and pace, the height it rests at, and a move at the end of a sentence:

| Mood | Size | Hops | Jiggle | Drift | End of a sentence |
|---|---|---|---|---|---|
| cheerful | 1.0 | 1.0 | 1.0 | 1.0, pace 1.0 | a happy double bounce |
| calm | 1.0 | 0.25 | 0.5 | 0.6, pace 0.55 | a slow exhale: shrinks a little |
| excited | 1.1 | 1.6 | 1.5 | 1.6, pace 1.5 | a tall jump with a big jiggle |
| gentle | 0.78 | 0.1 | 0.45 | 0.45, pace 0.45 | sinks lower and a little smaller |
| curious | 0.92 | 0.6 | 0.8 | wanders to one side and peeks back | a small rising hop, like a question |

- **The bot picks the mood of each reply.** It must not cost a round trip: no tool call for it. Prefer a short
  marker the instructions ask for at the start of every reply (for example `[calm]`), taken off by the reply's
  parser in funcore before the text is shown, kept, summarised or read aloud, and handed to the interface with the
  reply. A reply without a marker is cheerful. Add the line to `crates/funcore/assets/chat/robot.txt` and test
  that the marker never reaches the screen, the files or the speaker.
- The interface hands the mood to the robot as speaking begins; the jelly takes its numbers from it.

## Order of work

1. The speaker's level: measured, carried to the robot, used by `Jelly`; tests in funcore.
2. Pauses and the end of a reading from the level.
3. The moods' numbers in `Jelly`, chosen by a `Mood` value; tests that each behaves as the table says.
4. The bot's mood marker: instructions, parsing it off, handing it on; tests.
5. Docs: `docs/app/chat.md` (the marker), `docs/app/style-guide.md` (the speaking blob).

After each step run `scripts/gates.sh` (on macOS it runs in the Lima VM) and fix what fails before going on. The
flasher's `ffmpeg_encodes_recording` test fails here only because ffmpeg is not installed in the VM. Build with
`cargo r1 build`; do not flash, the owner flashes himself. Commit after each step.
