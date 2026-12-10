# King's Cup: a drinking game app

A plan for a King's Cup game in this fork of r1metal (journalbot). Read `docs/architecture.md` and
`docs/overview.md` in full first, and follow their rules: decisions and formats in funcore, effects in impshell,
one home for each concept, extend what exists before adding beside it. Build it after the round that is waiting
(Kit charging ripple, Cedar voice, screen on while speaking, longer first passage) has been built and flashed.

## Where it lives

- A new app under `APPS` on the screen tree (`ui/screen/tree.rs`), with its own screen (`Screen::KingsCup`) and its
  state in funcore (`domain/kings_cup` for the deck, turns and rules; `ui/screen/kings_cup.rs` for the screen).
- Drawn in the Kit look in every theme: dark rounded cards (`draw_round_card`, radius `card_inset`).

## Setup

- Starting a game asks for the players: hold and say the names ("Carlo, Mia, Jay and Sam"), or type them on the
  keyboard. The names said are written down by the speech model as other requests are, and split on commas and
  "and" in funcore; no language model is needed.
- Players can be added or removed mid-game by voice on the game's screen; the wheel on the turn line skips one.
- The turn moves to the next player after every card.

## The deck and the rules (classic, with the 3s as the bot's card)

52 cards, shuffled in funcore (`base::math::xorshift32` seeded from the clock).

| Card | Rule | Read aloud |
|---|---|---|
| A | WATERFALL: everyone drinks, stop only when the one before you stops | yes |
| 2 | YOU: pick someone to drink | yes |
| 3 | BOT'S QUESTION (see below) | yes |
| 4 | FLOOR: last to touch the floor drinks | yes |
| 5 | GUYS: the guys drink | yes |
| 6 | GIRLS: the girls drink | yes |
| 7 | HEAVEN: last to raise a hand drinks | yes |
| 8 | MATE: pick a mate, they drink when you drink; shown at the foot as `MATES: CARLO + MIA` | yes |
| 9 | RHYME: say a word, go round rhyming, first to fail drinks | yes |
| 10 | CATEGORIES: pick a category, go round, first stuck drinks | yes |
| J | MAKE A RULE: it stands at the foot for the rest of the game | yes |
| Q | QUESTIONS: ask only questions, first to answer normally drinks | yes |
| K | KING: pour into the cup; the fourth king drinks it all, `DRINK THE CUP`, and play goes on to the last card | yes |

## The screen

- Top: `MIA'S TURN` in the large writing, the cards left and the kings drawn (four dots, lit in the accent colour).
- `PICK A CARD` stands just under the king dots, above the fan, clear of the lifted card.
- **Picking: a hand fan.** The face-down cards fanned along the bottom, Kit backs (dark, rounded, accent rim and a
  crown). The wheel slides along the fan; the chosen card lifts. A click picks it.
- **Reveal: fly up, flip mid-air.** The picked card lifts out of the fan and flies to the middle, growing and
  turning over on the way (about 0.6 s). Its face: rank in the corner, a large suit in the middle, the
  rule's name under it, red suits in red. The rule's sentence fades in under the card, then `CLICK FOR JAY'S TURN`.
- While the picked card shows, the rest of the fan fades out and sinks a little (about 0.4 s), leaving the card
  alone; a click goes to the next turn, and the fan and `PICK A CARD` fade back in (about 0.35 s).
- Ongoing things stand at the foot in the small writing: mates, the Jack's rule.

## Read aloud

Every card is read in the conversation's voice (Cedar) with the player's name: "Mia drew an eight. Mate! Pick a
mate; they drink when you drink." Through the reader as a whole text (`aloud::Script`, a new `ReadingSource` for
the game), booked under its own kind in the cost screen.

## The 3s: the Bot's Question

- **Transition: the card bursts into the eyes.** The 3's face shows the bot's eyes in small orange dots and
  `BOT'S QUESTION`. After a beat the card fades and its dots fly out and gather into the robot's eyes, full size
  near the top, as the question fades in under them (about 0.8 s), like the ripple between the eyes' animations.
- **The question**, one of three kinds at random, written by a background language model request (as the bell's
  request is read, `domain/bell/state.rs`), given the player's name, the players, the kings drawn so far and the
  questions already asked this game, so none repeats:
  - **Trivia** with one clear answer; easy at first, harder with each king drawn.
  - **Who's most likely to...**: asked of the group; someone holds and says a name, and that player drinks.
  - **A dare**, light and party-safe: do it or drink.
- **The answer.** The player holds the button and answers; it is written down by the speech model, and for trivia
  the same model judges it against the answer it gave. The robot listens (level columns) while they speak and
  thinks (spinning pupils) while it judges.
- **The verdict**, shown and read aloud: right, `CORRECT` and the robot cheers, and the player gives a drink to
  someone they name; wrong, `WRONG`, the right answer shown, the robot slumps and the player drinks. For a dare,
  `NAILED IT` or `CHICKEN!`, the robot winking while the dare stands.
- Needs the network and the OpenAI key; without them a 3 falls back to the classic rule, ME: you drink.

## Round 1, built

The game and its screen, with numbered players (`PLAYER 1` ...) chosen 2 to 12 by the wheel: the deck, turns, kings,
mates and the jack's rule in `domain/kings_cup.rs`; the hand, the flight and the faces in `ui/view/cups.rs`. The 3 is
the classic ME until round 3. 
## Round 2, built

Names by the conversation (`start_kings_cup`, a hold on the game's screen talks to the robot), each card read aloud
(`ReadingSource::Game`, booked as the conversation's). 
## Round 3, built

The threes go to the conversation, the way the journal's check-in does: the card bursts into the eyes, the turn
passes, and the conversation opens over the game with the robot asking first (`Chore::Game`), the kinds in turn
(trivia, most likely to, trivia, dare), harder with the kings; the player answers by holding, and the robot judges.

## Order of work

1. The deck, the turns and the rules in funcore, with tests (shuffle, turns, kings, mates, the Jack's rule).
2. The screen: setup, the hand fan, the fly-up reveal, the foot lines.
3. Reading each card aloud.
4. The bot's question: the request, the answer, the verdict, the burst transition.
5. Docs: `docs/app/interface.md` (the app), `docs/app/chat.md` or `openai.md` (the question's request and cost).

After each step run `scripts/gates.sh` and fix what fails. The owner builds and flashes himself.
