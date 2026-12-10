//! King's Cup's screen: choosing how many play, the hand of cards the wheel runs along, the card picked and what
//! it asks of the table.

use super::bar::BarWords;
use super::{Screen, View};
use crate::domain::chat::message::{KINGS_CUP_NOTE, KINGS_CUP_SETUP_NOTE};
use crate::domain::kings_cup::{Card, FIRST_PLAYERS, Game, LEAST_PLAYERS, MOST_PLAYERS, to_said};
use crate::domain::scene::KINGS_CUP;
use crate::ui::Ui;
use crate::ui::robot::Reaction;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

// How long the hand takes to glide to the card the wheel comes to, a picked card to fly up and turn over, and the
// rest of the hand to fade out under it or in again, in nanoseconds.
const GLIDE_NS: u64 = 200_000_000;
pub(in crate::ui) const FLIGHT_NS: u64 = 600_000_000;
pub(in crate::ui) const FADE_NS: u64 = 400_000_000;
// The most letters of a player's name the screen writes.
const NAME_LETTERS: usize = 12;
// How long its rule takes to come in under the card once it has turned over.
pub(in crate::ui) const RULE_NS: u64 = 1_000_000_000;
// How long a three's card takes to burst into the robot's eyes before the robot asks.
pub(in crate::ui) const BURST_NS: u64 = 800_000_000;

/// Where a game stands on the screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::ui) enum Stage {
    // How many play is chosen.
    Setup,
    // The hand is fanned out to pick from.
    Hand,
    // The card picked shows with its rule.
    Shown(Card),
    // An eight's drawer picks a mate.
    Mate(Card),
    // A three's card bursts into the robot's eyes, which then ask its drawer.
    Burst(Card),
    // The deck's last card is drawn.
    Over(Card),
}

pub(in crate::ui) struct KingsCup {
    pub(in crate::ui) game: Option<Game>,
    pub(in crate::ui) players: usize,
    pub(in crate::ui) stage: Stage,
    // When the stage began.
    pub(in crate::ui) since_ns: u64,
    // The card of the hand the wheel stands on, from the left, and where the hand stood as it last moved, and when.
    pick: usize,
    glide: (f32, u64),
    // The mate an eight's drawer stands on.
    pub(in crate::ui) mate: usize,
    // The players' names as the conversation gave them, in the order they sit; none while they are numbered.
    names: Vec<String>,
    // What the robot says of the card picked last, which it reads aloud.
    said: String,
    // True once a click on the card past the hand's last asks to start over; the next click on it does.
    pub(in crate::ui) is_armed: bool,
}

impl KingsCup {
    pub(in crate::ui) const fn new() -> KingsCup {
        KingsCup {
            game: None,
            players: FIRST_PLAYERS,
            stage: Stage::Setup,
            since_ns: 0,
            pick: 0,
            glide: (0.0, 0),
            mate: 0,
            names: Vec::new(),
            said: String::new(),
            is_armed: false,
        }
    }

    /// True while the wheel stands on the card past the hand's last, which starts the game over.
    pub(in crate::ui) fn is_on_reset(&self) -> bool {
        self.game.as_ref().is_some_and(|game| self.pick >= game.cards_left())
    }

    /// A player as the screen names them, by their place at the table: their name in capitals, else `PLAYER 2`.
    pub(in crate::ui) fn name(&self, place: usize) -> String {
        self.names.get(place).map_or_else(|| format!("PLAYER {}", place + 1), |name| name.to_uppercase())
    }

    /// Where the hand stands at `now_ns`, gliding toward the card the wheel stands on.
    pub(in crate::ui) fn hand_at(&self, now_ns: u64) -> f32 {
        let (from, start_ns) = self.glide;
        let share = (now_ns.saturating_sub(start_ns) as f32 / GLIDE_NS as f32).min(1.0);
        let eased = share * share * (3.0 - 2.0 * share);
        from + (self.pick as f32 - from) * eased
    }

    fn begin(&mut self, stage: Stage, now_ns: u64) {
        (self.stage, self.since_ns) = (stage, now_ns);
    }
}

// A player as the robot calls them out: their name as given, else `Player 2`.
fn called(names: &[String], place: usize) -> String {
    names.get(place).cloned().unwrap_or_else(|| format!("Player {}", place + 1))
}

impl Ui {
    /// Begins a game with the players the conversation names, a line each, the first one's turn first.
    pub(super) fn start_kings_cup(&mut self, names: &str, now_ns: u64) {
        let names: Vec<String> = names
            .lines()
            .map(|name| name.trim().chars().take(NAME_LETTERS).collect::<String>())
            .filter(|name| !name.is_empty())
            .take(MOST_PLAYERS)
            .collect();
        self.kings_cup.players = names.len().max(LEAST_PLAYERS);
        self.kings_cup.names = names;
        self.deal_kings_cup(now_ns);
    }

    /// What the screen tells the conversation of where the user is: that King's Cup shows, or that a hold opened the
    /// conversation over it.
    pub fn chat_note(&self) -> Option<&'static str> {
        let is_game = self.screen == Some(Screen::KingsCup) || self.chat_opened_over() == Some(Screen::KingsCup);
        let is_setting_up = self.kings_cup.game.is_none() || self.kings_cup.stage == Stage::Setup;
        is_game.then_some(if is_setting_up { KINGS_CUP_SETUP_NOTE } else { KINGS_CUP_NOTE })
    }

    /// What the robot reads aloud on the game's screen: what it says of the card picked last.
    pub(super) fn kings_cup_script(&self) -> Option<&str> {
        let cup = &self.kings_cup;
        let is_said = matches!(cup.stage, Stage::Shown(_) | Stage::Over(_) | Stage::Mate(_));
        (self.screen == Some(Screen::KingsCup) && is_said && !cup.said.is_empty()).then_some(cup.said.as_str())
    }

    pub(super) fn open_kings_cup(&mut self) {
        self.screen = Some(Screen::KingsCup);
        let stage = if self.kings_cup.game.is_some() { Stage::Hand } else { Stage::Setup };
        self.kings_cup.begin(stage, self.frame_ns);
    }

    // A new game of the players chosen, its deck shuffled by the time it begins.
    fn deal_kings_cup(&mut self, now_ns: u64) {
        let seed = (now_ns ^ now_ns >> 32) as u32;
        let game = Game::new(self.kings_cup.players, seed);
        let middle = game.cards_left() / 2;
        let cup = &mut self.kings_cup;
        (cup.game, cup.pick, cup.glide) = (Some(game), middle, (middle as f32, now_ns));
        cup.said.clear();
        cup.is_armed = false;
        cup.begin(Stage::Hand, now_ns);
    }

    pub(super) fn click_kings_cup(&mut self, now_ns: u64) {
        if self.kings_cup.stage == Stage::Setup || self.kings_cup.game.is_none() {
            return self.deal_kings_cup(now_ns);
        }
        // Two clicks on the card past the hand's last start over, as the game began.
        if self.kings_cup.stage == Stage::Hand && self.kings_cup.is_on_reset() {
            let cup = &mut self.kings_cup;
            if core::mem::replace(&mut cup.is_armed, true) {
                (cup.game, cup.is_armed) = (None, false);
                cup.begin(Stage::Setup, now_ns);
                self.react(Reaction::Shake, now_ns);
            }
            return;
        }
        let cup = &mut self.kings_cup;
        let Some(game) = cup.game.as_mut() else {
            return;
        };
        let (stage, reaction) = match cup.stage {
            Stage::Setup => return,
            Stage::Hand => {
                let Some(card) = game.pick(cup.pick) else {
                    return;
                };
                cup.pick = cup.pick.min(game.cards_left().saturating_sub(1));
                cup.glide = (cup.pick as f32, now_ns);
                let is_over = game.is_over();
                let said = to_said(&called(&cup.names, game.turn()), card, game.is_cup_drunk());
                cup.said = said;
                let reaction = match (card.is_king(), game.is_cup_drunk()) {
                    (true, true) => Some(Reaction::Cheer),
                    (true, false) => Some(Reaction::Proud),
                    (false, _) => None,
                };
                (if is_over { Stage::Over(card) } else { Stage::Shown(card) }, reaction)
            }
            Stage::Shown(card) if card.is_question() => (Stage::Burst(card), None),
            Stage::Burst(_) => return,
            Stage::Shown(card) if card.is_mate() => {
                cup.mate = game.other(game.turn(), 1);
                (Stage::Mate(card), None)
            }
            Stage::Shown(card) => {
                if card.is_rule() {
                    game.make_rule();
                }
                game.pass();
                (Stage::Hand, None)
            }
            Stage::Mate(_) => {
                game.pair(cup.mate);
                game.pass();
                (Stage::Hand, Some(Reaction::Nod))
            }
            Stage::Over(_) => {
                cup.game = None;
                (Stage::Setup, None)
            }
        };
        let is_picked = matches!(stage, Stage::Shown(_) | Stage::Over(_));
        self.kings_cup.begin(stage, now_ns);
        if is_picked {
            self.read_aloud_anew();
        }
        if let Some(reaction) = reaction {
            self.react(reaction, now_ns);
        }
    }

    /// Once a three's card has burst into the eyes, passes the turn and opens the conversation over the game, the
    /// robot asking its drawer; going back returns to the next player's hand.
    pub(in crate::ui) fn advance_kings_cup(&mut self, now_ns: u64) {
        let cup = &mut self.kings_cup;
        let Stage::Burst(_) = cup.stage else {
            return;
        };
        if now_ns.saturating_sub(cup.since_ns) < BURST_NS {
            return;
        }
        let Some(game) = cup.game.as_mut() else {
            return;
        };
        let told = game.ask(&called(&cup.names, game.turn()));
        game.pass();
        cup.begin(Stage::Hand, now_ns);
        self.hush();
        self.open_chat_told(told, now_ns);
    }

    pub(super) fn wheel_kings_cup(&mut self, detents: i32, now_ns: u64) {
        let cup = &mut self.kings_cup;
        match (cup.stage, cup.game.as_ref()) {
            (Stage::Setup, _) | (_, None) => {
                let players = cup.players as i32 + detents.signum();
                cup.players = players.clamp(LEAST_PLAYERS as i32, MOST_PLAYERS as i32) as usize;
            }
            (Stage::Hand, Some(game)) => {
                // One place past the last card is the one that starts over.
                cup.is_armed = false;
                let last = game.cards_left() as i32;
                let pick = (cup.pick as i32 + detents.signum()).clamp(0, last) as usize;
                if pick != cup.pick {
                    cup.glide = (cup.hand_at(now_ns), now_ns);
                    cup.pick = pick;
                }
            }
            (Stage::Mate(_), Some(game)) => cup.mate = game.other(cup.mate, detents),
            (Stage::Shown(_) | Stage::Over(_) | Stage::Burst(_), Some(_)) => {}
        }
    }

    /// True while the game's screen moves: the hand glides or fades, or a card flies up and its rule comes in.
    pub(in crate::ui) fn does_cup_move(&self) -> bool {
        let cup = &self.kings_cup;
        let since = self.frame_ns.saturating_sub(cup.since_ns);
        let is_gliding = self.frame_ns.saturating_sub(cup.glide.1) < GLIDE_NS;
        self.screen == Some(Screen::KingsCup) && (since < RULE_NS || is_gliding)
    }

    pub(super) fn view_kings_cup<'a>(&'a self, word: &'a mut String) -> View<'a> {
        let cup = &self.kings_cup;
        match cup.game.as_ref().filter(|_| cup.stage != Stage::Setup) {
            Some(game) => {
                let _ = write!(word, "{}'S TURN", cup.name(game.turn()));
            }
            None => {
                let _ = write!(word, "{} PLAYERS", cup.players);
            }
        }
        let subject: &'a str = word;
        View::KingsCup { name: KINGS_CUP, words: BarWords { subject: Some(subject), ..BarWords::default() } }
    }
}
