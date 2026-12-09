# Pet: a Tamagotchi-like theme

A plan for a seventh theme in this fork of r1metal (journalbot), in which home is a virtual pet: the dot-matrix
eyes the robot is drawn as in this fork. Read `docs/architecture.md`, `docs/overview.md` and
`docs/app/style-guide.md` in full first, and follow their rules: decisions and formats in funcore, effects in
impshell, one home for each concept, extend what exists before adding beside it. `JOURNAL_PLAN.md` was built the
same way and is a good model of the steps.

## The screen

The display is 480x640, portrait. Home in this theme, top to bottom:

1. **Status line**: the time at the left, the battery at the right (`CornerStyle::Top`, as Deck's home has).
2. **Three need meters**, one under another, each an **icon, no word**, then 5 dots that light from the left:
   food (`restaurant` or `lunch_dining`), sleep (`bedtime`), fun (`star` or `mood`), Material icons as every icon
   here. A meter at 1 dot draws its lit dot in the mark colour.
3. **The pet**: the robot, drawn as the dot eyes (`ui/robot/dots.rs`), large, in the middle. It is the robot,
   seated in a new `HomeSeat` place, not a second drawing.
4. **Actions**: five icons in a row near the foot, as chunky as the dot style allows, the wheel moving the
   selection and the selected one's name under the row: **CHAT, FEED, PLAY, NAP, APPS**. A click does the
   selected action. **APPS** opens the normal menus (the tree's home as Dial lays it out, or the `EVERYTHING`
   branch Companion uses), so every other feature stays one click away.
5. **Holding the button talks to the bot without leaving home**, as Deck's home now does (`does_card_talk` in
   `ui/screen/chat.rs`): extend that to this theme's home, the pet's eyes listening as the dots' listening
   animation already shows.

The theme's card on THEMES, its name and its line: `PET`, `A FRIEND THAT NEEDS YOU` (words in `ui/words.rs`).
Menus below home are laid out as Dial's are.

## The needs

Three needs, each 0 to 5 (or finer inside, shown in 5 steps): **food, sleep, fun**.

- **They fall slowly over time**, a step every few hours, fun fastest. Nothing runs while the device sleeps: the
  state keeps the time it was last brought up to date, and catches up from the clock whenever the interface
  wakes or a pass reads it (the same way the bell and the news reckon from stamps). funcore takes the time as a
  value; no clock read in funcore.
- **Normal use fills them**:
  - food: while the battery charges (the battery meter's report the Ui already takes, `set_reading`).
  - sleep: while the device sleeps, and at night (local hours, from the settings' offset); a low battery makes
    the pet sleepy.
  - fun: a turn of the conversation, and opening a feature (the uses the interface already counts,
    `domain/uses.rs`), each a small step, with a cap per hour so spamming does nothing.
- **The actions top them up too**: FEED fills food a step (with a short eating animation), NAP lets the pet sleep a
  while (eyes shut, the screen dims sooner), PLAY opens the mini-game, whose catches fill fun.
- **Neglect only makes it sad**: never death, never running away. Moods follow the lowest need: content, hungry,
  sleepy, bored, sad (two or more needs at 1 or 0).

The state is a new funcore domain module (`domain/pet`): the needs, the time last reckoned, what each event does
to them, and the mood they make. It is saved with the settings or in a file of its own under `.r1metal`
(see `docs/firmware/storage.md`), read at start, and listed in the storage table and the backup.

## The pet's moods

The eyes already move by the robot's gestures and looks (`ui/robot/gestures.rs`, `look.rs`). Each mood sets the
look the robot rests in and weights the idle gestures it makes, as `Mood::Usual` and `Mood::Worried` already do
(`ui/robot/mod.rs`): content (as now, happy arcs now and then), hungry (droopy, glancing down at FEED), sleepy
(half-shut, slow blinks, falling asleep sooner), bored (wandering, sighing), sad (low, slow). Extend `Mood`; do
not add a second animation system. Keep the robot's rests between gestures: no animation that runs all the time.

## Extras

- **The bot knows its mood**: the chat's instructions (`domain/chat/instructions.rs`, built as the onboarding
  and journal modes add their parts) get one line about the pet's needs and mood, so the bot can mention them
  ("I'm starving, plug me in?") without dwelling on them. Only in this theme.
- **Asks for attention**: when a need falls to 1, the pet lights the screen once and plays the notice sound
  (`Ui::notice`), at most once every few hours, never at night (the same night hours as sleep) and never while the
  sounds are off. If the device is asleep, this needs a clock alarm like the journal's reminder
  (`Reason::Journal` in `hw/power/alarm.rs` is the model); a wake for the pet alone should be rare.
- **Mini-game for PLAY: "Catch"** (the owner may still swap it for another game). A dot falls from the top of the
  grid; the wheel steers the pet's eyes left and right along the foot; a caught dot fills fun a little and the
  next falls faster; three misses end the round, and the score shows. A left swipe or the button leaves. The
  game's state and rules in funcore, tested; it runs at full frame rate only while it shows.

## Where it fits

- **A new theme**: a `Theme::Pet` in `gfx/theme.rs` (`THEMES`, its word for the settings file), a `PetLayout` in
  `ui/layout/pet.rs` beside `dial.rs` (most of its `Look` from Dial's), its arms in `layout_of`,
  `ui/words.rs` (name and line), the settings' parse, and its card on THEMES. Follow every place `Theme::Rail`
  is named.
- **The home**: a new `HomeSeat` and `HomeStyle` values for the meters and the action row, laid out in the layout
  and drawn by elements that know no screen (the style guide's rules on elements, layouts and screens).
- **The actions**: nodes of their own for this theme's home (the tree's `TREE` and `SUGGESTED` show how a theme
  has its own home), each a `Use` with its word for the robot (`use_device`), APPS a branch to the rest.

## Order of work

1. `domain/pet`: needs, decay by time, events, mood, its file; tests (funcore only).
2. The theme with Dial's look, its name, card and settings word; home still Dial's.
3. The pet's home: meters, the robot as the pet, the action row and APPS; hold to talk on home.
4. The moods in the robot's looks and gestures.
5. Normal use feeding the needs: charging, sleep and night, conversation turns and uses.
6. FEED and NAP, then the Catch game for PLAY.
7. The bot's line about the pet, then the attention chime and its alarm.
8. Docs: `docs/app/interface.md` (the theme), `docs/app/chat.md` (the line), `docs/firmware/storage.md`.

After each step run `scripts/gates.sh` (on macOS it runs in the Lima VM) and fix what fails before going on. The
flasher's `ffmpeg_encodes_recording` test fails here only because ffmpeg is not installed in the VM. Build with
`cargo r1 build`; do not flash, the owner flashes himself. Commit after each step.

## Other changes already in this fork

- Dot-matrix eyes replace the robot (`ui/robot/dots.rs`, `AS_DOTS`), with listening, thinking, speaking and
  wake-up animations, a soft oval edge, and an eyes menu icon; no tilt (`robot::TURNS`).
- Signal is hidden (`unused` in `ui/screen/tree.rs`).
- The journal check-in (`JOURNAL_PLAN.md`).
- On Deck's home a hold talks to the bot without opening the conversation (`does_card_talk`).
