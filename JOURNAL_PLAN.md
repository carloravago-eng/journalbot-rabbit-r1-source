# Journal: a guided evening check-in

A plan for adding a journal to this fork of r1metal (journalbot). Read `docs/architecture.md` and
`docs/overview.md` in full first, and follow their rules: decisions and formats in funcore, effects in
impshell, one home for each concept, extend what exists before adding anything beside it.

## What the owner wants

- A **JOURNAL** line **on home**, beside CHAT, CAMERA and the rest.
- Opening it starts a **guided check-in**: the bot asks **3 or 4 short questions, one at a time**, by voice
  as the conversation normally works. Suggested questions (the bot may adapt them to what it hears):
  how the day went overall; the best part; anything that bothered them; anything to remember or do.
- When the owner is done (or after the last question), the bot writes **one journal entry for the day**,
  written **by the bot about the owner, in the third person** ("Carlo went to..."), never "I". It holds,
  in this order:
  1. `## Day`: a short write-up, one to three paragraphs.
  2. `## Highlights`: a bullet list.
  3. `## Mood`: a word or two for how the day felt.
  4. `## To remember`: bullet list of to-dos and ideas that came up; omit the section when there are none.
- The entry is **saved as a dated file**, one per day. A second check-in the same day **replaces** that
  day's entry, with what the earlier one held folded into it rather than lost.
- A **Journal screen** lists the entries newest first and opens one to read, like DAYS does.
- A **built-in nightly reminder**: a setting for the hour (off, or 0 to 23, local time) at which the
  device rings and offers the check-in. Off on a new device.
- Not wanted: Signal (hidden in this fork), any new model choice. The check-in uses the chat's own
  model and reasoning settings.

## Where it fits (existing pieces to build from)

- **Home entry**: `TREE` in `crates/funcore/src/ui/screen/tree.rs`. A new `Node` with a new `Use` or
  `Destination` variant, its word, its opening in `perform` or `open_destination`, and its word for the
  robot in `tools::parse_destination` (see "The tree" in `docs/architecture.md`).
- **A guided flow inside the chat**: onboarding is the model to follow. It adds its own instructions
  (`crates/funcore/assets/chat/onboarding.txt`, `domain/chat/onboarding.rs`), its own tools
  (`profile`, `end_onboarding` in `domain/chat/tools.rs`) and ends itself. The check-in should be a mode of
  the conversation the same way: entered from the JOURNAL line, with a `journal.txt` instructions asset
  and its own tool, and leaving the mode once the entry is written or the owner moves on.
- **Saving the entry**: a new tool for the bot, for example `write_journal` with the entry's Markdown, in
  `domain/chat/tools.rs` beside `save_memory`. The daily recollections are the closest precedent for a
  dated file the chat thread writes: `chat/days/yyyymmdd.md`, written by `recall` (see
  `docs/app/chat.md`, Recollection, and `domain/chat/recollect.rs`). Keep entries at
  `chat/journal/yyyymmdd.md`, with the heading and source line every Markdown file of the device starts
  with (`domain/paper/sheet.rs`).
- **The Journal screen**: the DAYS screen lists `chat/days` through `Shelf::Days`
  (`domain/shelf.rs`, `ui/screen/memos.rs`, `Destination::Days` in `tree.rs`). Add `Shelf::Journal` and
  a `Destination::Journal` that works the same way, rather than a new kind of list.
- **The reminder's setting**: `Setting::Edition` (the daily news hour, `daily_news` in the settings file,
  `domain/settings.rs`, `ui/screen/settings.rs`) is exactly this kind of setting; copy its shape for a
  `Setting::Journal` hour, stored as `journal HOUR` or `journal off`, with its line in a JOURNAL menu under
  FEATURES or beside the home entry.
- **The reminder's ring**: first check whether the bell (`domain/bell`) can hold a repeating daily entry;
  if it can, the setting keeps one bell entry in step and the ring opens the check-in. If not, add a
  `Reason::Journal` beside `Reason::DailyNews` in `hw/power/alarm.rs`, set through `Alarm::arm` alone, as
  `docs/firmware/sleep.md` describes, and have the ring offer the check-in through the bell's window.
- **Docs**: update `docs/app/chat.md`, `docs/app/interface.md` and `docs/firmware/storage.md` for the new
  mode, screen, file and setting, as every change here does.

## Order of work

1. The `write_journal` tool and the file it writes, with tests (funcore only).
2. The check-in mode: `journal.txt`, entering and leaving the mode, tests of the instructions it adds.
3. The JOURNAL home line that opens the chat in check-in mode.
4. The Journal screen (`Shelf::Journal`).
5. The reminder setting, then its ring.
6. Docs.

After each step run `scripts/gates.sh` (on macOS it runs in the Lima VM) and fix what fails before going
on. The flasher's `ffmpeg_encodes_recording` test fails here only because ffmpeg is not installed in the
VM; it is unrelated. Build with `cargo r1 build`; do not flash, the owner flashes himself.

## Other changes already in this fork

- Dot-matrix eyes replace the robot (`crates/funcore/src/ui/robot/dots.rs`, `AS_DOTS` in
  `ui/robot/mod.rs`), with listening, thinking, speaking and wake-up animations, and an eyes menu icon
  (`assets/icons/eyes.svg`, `robot::ICON`). A bars style (`bars.rs`) is kept behind `AS_BARS`.
- The robot does not turn with the accelerometer (`robot::TURNS`, used by `Ui::tilts`).
- Signal, its calls, its settings and its tool are hidden (`unused` in `ui/screen/tree.rs`).
