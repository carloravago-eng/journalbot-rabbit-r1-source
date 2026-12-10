//! King's Cup: the deck the players pick from, whose turn it is, the kings poured into the cup and what stands
//! at the table's foot: who is whose mate, and who made the last rule.

use crate::base::math::next_random;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// How many play at the least, the most, and as a new game begins.
pub(crate) const LEAST_PLAYERS: usize = 2;
pub(crate) const MOST_PLAYERS: usize = 12;
pub(crate) const FIRST_PLAYERS: usize = 4;
// The fourth king drawn drinks the cup; the game goes on to the deck's last card.
const KINGS: u8 = 4;
const RANKS: u8 = 13;
const ACE: u8 = 1;
const QUESTION: u8 = 3;
const MATE: u8 = 8;
const JACK: u8 = 11;
const KING: u8 = 13;
const RANK_WORDS: [&str; RANKS as usize] = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"];
// Each rank as it is said, and what is said once the fourth king is drawn.
const SPOKEN: [&str; RANKS as usize] = [
    "an ace", "a two", "a three", "a four", "a five", "a six", "a seven", "an eight", "a nine", "a ten", "a jack",
    "a queen", "a king",
];
const CUP_DRUNK: &str = "That's the fourth king: drink the cup!";
// Each rank's rule: its name and what it asks, as the card and the line under it show them.
const RULES: [(&str, &str); RANKS as usize] = [
    ("WATERFALL", "Everyone drinks. Stop only when the one before you stops."),
    ("YOU", "Pick someone to drink."),
    ("BOT'S QUESTION", "The bot asks you something. Get it wrong and you drink; right, and you give one."),
    ("FLOOR", "Last to touch the floor drinks."),
    ("GUYS", "All the guys drink."),
    ("GIRLS", "All the girls drink."),
    ("HEAVEN", "Last to raise a hand drinks."),
    ("MATE", "Pick a mate. They drink when you drink."),
    ("RHYME", "Say a word. Go round rhyming. First to fail drinks."),
    ("CATEGORIES", "Pick a category. Go round naming it. First stuck drinks."),
    ("MAKE A RULE", "Set a rule for the rest of the game."),
    ("QUESTIONS", "Ask only questions. First to answer drinks."),
    ("KING", "Pour into the cup. The fourth king drinks it all."),
];

/// A card's suit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Suit {
    Spades,
    Hearts,
    Diamonds,
    Clubs,
}

const SUITS: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];

impl Suit {
    /// True for hearts and diamonds, drawn in red.
    pub(crate) const fn is_red(self) -> bool {
        matches!(self, Suit::Hearts | Suit::Diamonds)
    }
}

/// A card of the deck: its rank, the ace 1 to the king 13, and its suit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Card {
    rank: u8,
    pub(crate) suit: Suit,
}

impl Card {
    const fn at(&self) -> usize {
        (self.rank - ACE) as usize
    }

    /// Its rank as the card's corner shows it: `A`, `10`, `K`.
    pub(crate) const fn rank_word(&self) -> &'static str {
        RANK_WORDS[self.at()]
    }

    /// Its rule's name, which the card shows under its suit.
    pub(crate) const fn rule_name(&self) -> &'static str {
        RULES[self.at()].0
    }

    /// What its rule asks, which shows under the card.
    pub(crate) const fn rule_text(&self) -> &'static str {
        RULES[self.at()].1
    }

    pub(crate) const fn is_king(&self) -> bool {
        self.rank == KING
    }

    /// True for the three, which the robot asks a question of its drawer for.
    pub(crate) const fn is_question(&self) -> bool {
        self.rank == QUESTION
    }

    /// True for the eight, whose drawer picks a mate.
    pub(crate) const fn is_mate(&self) -> bool {
        self.rank == MATE
    }

    /// True for the jack, whose drawer makes a rule.
    pub(crate) const fn is_rule(&self) -> bool {
        self.rank == JACK
    }
}

// The kinds of question a three brings, in the turn they come round in: trivia twice as often as the others.
const KINDS: [&str; 4] = [
    "Ask {NAME} one trivia question with a single clear answer, {LEVEL}.",
    "Ask the whole table a \"who's most likely to\" question, {LEVEL}; whoever they name drinks.",
    "Ask {NAME} one trivia question with a single clear answer, {LEVEL}, on another subject than the last.",
    "Give {NAME} a light, harmless dare to do right now, at the table; if they will not, they drink.",
];
// How hard a question is by the kings drawn so far.
const LEVELS: [&str; 3] = ["easy, for a party", "medium", "hard, for people who know their stuff"];
const QUESTION_TASK: &str = "[King's Cup: {NAME} drew a three, the bot's question. {KIND} Ask it now, by name, in one or two short spoken sentences, and wait for the answer. When it comes, judge it fairly: a trivia answer is right when it means the right thing, however it is said or nearly said; say whether it was, give the right answer when it was not, and end with who drinks: wrong, they drink; right, they give a drink to someone they choose. Keep it short and playful, and never repeat a question asked this game.]";

/// What the robot says of a card a player drew: `Mia drew an eight. Mate! Pick a mate. They drink when you drink.`,
/// and of the fourth king that it drinks the cup.
pub(crate) fn to_said(name: &str, card: Card, is_cup_drunk: bool) -> String {
    let rule = card.rule_name();
    let mut letters = rule.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    let rest: String = letters.map(|letter| letter.to_ascii_lowercase()).collect();
    let mut said = format!("{name} drew {}. {}{rest}! {}", SPOKEN[card.at()], first.unwrap_or(' '), card.rule_text());
    if card.is_king() && is_cup_drunk {
        said.push(' ');
        said.push_str(CUP_DRUNK);
    }
    said
}

/// A game of King's Cup: what is left of the deck and where the table stands.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Game {
    deck: Vec<Card>,
    players: usize,
    turn: usize,
    kings: u8,
    // Each pair of mates, by their places at the table.
    mates: Vec<(usize, usize)>,
    // Who made the rule that stands, by their place.
    rule_maker: Option<usize>,
    // How many questions the threes have brought.
    questions: usize,
}

impl Game {
    /// A new game of `players`, its deck shuffled by `seed`.
    pub(crate) fn new(players: usize, seed: u32) -> Game {
        let mut deck: Vec<Card> =
            SUITS.iter().flat_map(|suit| (ACE..=KING).map(|rank| Card { rank, suit: *suit })).collect();
        // Fisher and Yates' shuffle, a state that is never nought.
        let mut state = seed | 1;
        for at in (1..deck.len()).rev() {
            let other = next_random(&mut state) as usize % (at + 1);
            deck.swap(at, other);
        }
        let players = players.clamp(LEAST_PLAYERS, MOST_PLAYERS);
        Game { deck, players, turn: 0, kings: 0, mates: Vec::new(), rule_maker: None, questions: 0 }
    }

    /// The place of the player whose turn it is, from 0.
    pub(crate) const fn turn(&self) -> usize {
        self.turn
    }

    /// The place of the player whose turn is next.
    pub(crate) const fn next(&self) -> usize {
        (self.turn + 1) % self.players
    }

    pub(crate) const fn kings(&self) -> u8 {
        self.kings
    }

    pub(crate) fn cards_left(&self) -> usize {
        self.deck.len()
    }

    /// True once the fourth king is drawn, whose drawer drinks the cup.
    pub(crate) const fn is_cup_drunk(&self) -> bool {
        self.kings >= KINGS
    }

    /// True once the deck is empty.
    pub(crate) fn is_over(&self) -> bool {
        self.deck.is_empty()
    }

    /// Takes the card at `at` from what is left of the deck, the last one where `at` is past it; none once the
    /// game is over.
    pub(crate) fn pick(&mut self, at: usize) -> Option<Card> {
        if self.is_over() {
            return None;
        }
        let card = self.deck.remove(at.min(self.deck.len() - 1));
        self.kings += u8::from(card.is_king());
        Some(card)
    }

    /// Passes the turn to the next player.
    pub(crate) const fn pass(&mut self) {
        self.turn = self.next();
    }

    /// The player another way round the table from `from`, `way` places on, never the one whose turn it is.
    pub(crate) const fn other(&self, from: usize, way: i32) -> usize {
        let players = self.players as i32;
        let mut at = from as i32;
        loop {
            at = (at + way.signum() + players) % players;
            if at as usize != self.turn {
                return at as usize;
            }
        }
    }

    /// Makes `mate` the mate of the player whose turn it is, in place of a mate either had.
    pub(crate) fn pair(&mut self, mate: usize) {
        let turn = self.turn;
        self.mates.retain(|(one, other)| ![turn, mate].contains(one) && ![turn, mate].contains(other));
        if mate != turn {
            self.mates.push((turn, mate));
        }
    }

    pub(crate) fn mates(&self) -> &[(usize, usize)] {
        &self.mates
    }

    /// Notes that the player whose turn it is made a rule, which stands in the place of the last.
    pub(crate) const fn make_rule(&mut self) {
        self.rule_maker = Some(self.turn);
    }

    pub(crate) const fn rule_maker(&self) -> Option<usize> {
        self.rule_maker
    }

    /// What the robot is told to ask the player called `name` who drew a three: the next kind of question in turn,
    /// harder the more kings are drawn.
    pub(crate) fn ask(&mut self, name: &str) -> String {
        let kind = KINDS[self.questions % KINDS.len()];
        self.questions += 1;
        let level = LEVELS[usize::from(self.kings).div_ceil(2)];
        let kind = kind.replace("{LEVEL}", level);
        QUESTION_TASK.replace("{KIND}", &kind).replace("{NAME}", name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deck_is_whole_and_shuffled() {
        let game = Game::new(FIRST_PLAYERS, 7);
        assert_eq!(game.cards_left(), 52);
        for suit in SUITS {
            for rank in ACE..=KING {
                assert!(game.deck.contains(&Card { rank, suit }), "{rank} of {suit:?}");
            }
        }
        assert_ne!(Game::new(FIRST_PLAYERS, 7).deck, Game::new(FIRST_PLAYERS, 8).deck, "a seed shuffles its own way");
        assert_eq!(Game::new(FIRST_PLAYERS, 7), game, "and the same seed the same way");
    }

    #[test]
    fn turns_go_round() {
        let mut game = Game::new(3, 1);
        assert_eq!((game.turn(), game.next()), (0, 1));
        game.pass();
        game.pass();
        assert_eq!((game.turn(), game.next()), (2, 0), "the last player passes to the first");
        assert_eq!(Game::new(1, 1).players, LEAST_PLAYERS);
        assert_eq!(Game::new(40, 1).players, MOST_PLAYERS);
    }

    #[test]
    fn cup_drunk_at_fourth_king_and_play_goes_on() {
        let mut game = Game::new(FIRST_PLAYERS, 3);
        let (mut kings, mut picks) = (0, 0);
        while let Some(card) = game.pick(0) {
            kings += u8::from(card.is_king());
            picks += 1;
            assert_eq!((game.kings(), game.is_cup_drunk()), (kings, kings == KINGS));
        }
        assert_eq!(picks, 52, "every card is played, the fourth king or not");
        assert!(game.is_over() && game.pick(0).is_none());
        let mut game = Game::new(FIRST_PLAYERS, 3);
        let left = game.cards_left();
        assert!(game.pick(500).is_some() && game.cards_left() == left - 1, "a place past the deck takes the last");
    }

    #[test]
    fn threes_ask_in_turn_and_harder() {
        let mut game = Game::new(4, 1);
        let asked: Vec<String> = (0..4).map(|_| game.ask("Mia")).collect();
        assert!(asked[0].contains("Ask Mia one trivia question") && asked[0].contains("easy"), "{}", asked[0]);
        assert!(asked[1].contains("whole table") && asked[3].contains("dare"));
        assert!(asked.iter().all(|task| task.starts_with("[King's Cup: Mia drew a three") && !task.contains('{')));
        game.kings = 4;
        assert!(game.ask("Jay").contains("hard"), "harder once the kings are out");
        assert!(Card { rank: QUESTION, suit: Suit::Spades }.is_question());
    }

    #[test]
    fn mates_and_rules() {
        let mut game = Game::new(4, 1);
        assert_eq!((game.other(0, 1), game.other(1, -1), game.other(3, 1)), (1, 3, 1), "never the drawer");
        game.pair(2);
        assert_eq!(game.mates(), [(0, 2)]);
        game.pass();
        game.pair(2);
        assert_eq!(game.mates(), [(1, 2)], "a new mate takes the place of the old");
        game.make_rule();
        assert_eq!(game.rule_maker(), Some(1));
        let card = Card { rank: MATE, suit: Suit::Hearts };
        assert!(card.is_mate() && card.suit.is_red() && !card.is_king());
        assert_eq!((card.rank_word(), card.rule_name()), ("8", "MATE"));
        assert_eq!(to_said("Mia", card, false), "Mia drew an eight. Mate! Pick a mate. They drink when you drink.");
        let king = Card { rank: KING, suit: Suit::Spades };
        assert!(
            to_said("Jay", king, true).ends_with("drink the cup!")
                && !to_said("Jay", king, false).ends_with("drink the cup!")
        );
        assert!(
            to_said("Sam", Card { rank: JACK, suit: Suit::Hearts }, false).starts_with("Sam drew a jack. Make a rule!")
        );
        let jack = Card { rank: JACK, suit: Suit::Clubs };
        assert!(jack.is_rule() && !jack.suit.is_red() && jack.rule_text().starts_with("Set a rule"));
    }
}
