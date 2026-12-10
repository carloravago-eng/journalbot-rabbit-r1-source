//! King's Cup drawn: how many play, the hand of cards along the foot, the picked card flying up and turning over,
//! and the rule it asks under it.

use crate::base::math::{round, sine_cosine};
use crate::base::pixel::Color;
use crate::domain::kings_cup::{Card, Suit};
use crate::gfx::Rect;
use crate::gfx::font::Font;
use crate::gfx::pen::Pen;
use crate::ui::Ui;
use crate::ui::kit::{draw_round_card, mix_colour};
use crate::ui::screen::kings_cup::{BURST_NS, FADE_NS, FLIGHT_NS, RULE_NS, Stage};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::f32::consts::PI;

// The suits and the crown on a card's back, as dots: a row each, `X` lit.
const SPADE: [&str; 7] = ["...X...", "..XXX..", ".XXXXX.", "XXXXXXX", "XXXXXXX", "...X...", "..XXX.."];
const HEART: [&str; 6] = [".XX.XX.", "XXXXXXX", "XXXXXXX", ".XXXXX.", "..XXX..", "...X..."];
const DIAMOND: [&str; 7] = ["...X...", "..XXX..", ".XXXXX.", "XXXXXXX", ".XXXXX.", "..XXX..", "...X..."];
const CLUB: [&str; 7] = ["..XXX..", "..XXX..", "XXXXXXX", "XXXXXXX", "XX.X.XX", "...X...", "..XXX.."];
// The robot's eyes, as a three's card shows them and as they burst from it.
const EYES: [&str; 5] = [".XX...XX.", "XXXX.XXXX", "XXXX.XXXX", "XXXX.XXXX", ".XX...XX."];
// How far the burst's dots swirl out on their way, in widths of the eyes' dots.
const SWIRL: f32 = 4.0;
const CROWN: [&str; 5] = ["X..X..X", "XX.X.XX", "XXXXXXX", "XXXXXXX", ".XXXXX."];
const DOT_POINTS: usize = 10;
// A dot's radius as a share of the space between dots.
const DOT: f32 = 0.42;
// In hundredths of the room's width: a card of the hand, the card picked, and how far apart the hand's cards
// stand; a card's height to its width, in fifths and in thirds.
const HAND_CARD: i32 = 27;
const BIG_CARD: i32 = 58;
const HAND_STEP: f32 = 0.55;
const HAND_CARDS: i32 = 4;
// How far the picked card rises over the path it flies, and the hand sinks as it fades, in gaps.
const RISE: f32 = 5.0;
const SINK: f32 = 4.0;
// The rim of a card's back, in pixels.
const RIM: i32 = 3;

const fn suit_dots(suit: Suit) -> &'static [&'static str] {
    match suit {
        Suit::Spades => &SPADE,
        Suit::Hearts => &HEART,
        Suit::Diamonds => &DIAMOND,
        Suit::Clubs => &CLUB,
    }
}

fn ease(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

fn sine(radians: f32) -> f32 {
    sine_cosine(f64::from(radians) / f64::from(2.0 * PI)).0 as f32
}

fn cosine(radians: f32) -> f32 {
    sine_cosine(f64::from(radians) / f64::from(2.0 * PI)).1 as f32
}

fn mix_step(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

fn share_of(since_ns: u64, span_ns: u64) -> f32 {
    since_ns as f32 / span_ns as f32
}

// Dots lit as `rows` has them, centred on `centre`, `step` apart.
fn draw_dots(pen: &mut Pen<'_, '_>, rows: &[&str], (centre, step): ((f32, f32), f32), (ink, ground): (Color, Color)) {
    let width = rows.iter().map(|row| row.len()).max().unwrap_or(0) as f32;
    let (left, top) = (centre.0 - (width - 1.0) * step / 2.0, centre.1 - (rows.len() as f32 - 1.0) * step / 2.0);
    let radius = step * DOT;
    pen.cover(ink, ground, |mask| {
        for (row, line) in rows.iter().enumerate() {
            for (column, _) in line.char_indices().filter(|(_, lit)| *lit == 'X') {
                let (x, y) = (left + column as f32 * step, top + row as f32 * step);
                mask.outline((0..DOT_POINTS).map(move |point| {
                    let (sine, cosine) = sine_cosine(point as f64 / DOT_POINTS as f64);
                    (x + radius * cosine as f32, y + radius * sine as f32)
                }));
            }
        }
    });
}

// The words of `text` in lines no wider than `width` in `font`.
fn wrap(text: &str, font: &Font, width: i32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let tried = if line.is_empty() { String::from(word) } else { format!("{line} {word}") };
        if font.text_width(&tried) > width && !line.is_empty() {
            lines.push(core::mem::replace(&mut line, String::from(word)));
        } else {
            line = tried;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

impl Ui {
    // Text centred across the screen at `top`.
    fn centre_text(&self, pen: &mut Pen<'_, '_>, (font, scale): (&Font, i32), top: i32, text: &str, colour: Color) {
        let left = (self.ruler.width - font.text_width(text) * scale) / 2;
        pen.text(None, font, (left, top), text, colour, scale);
    }

    // A card's back in `area`, faded toward the background by `fade`.
    fn draw_card_back(&self, pen: &mut Pen<'_, '_>, area: Rect, fade: f32) {
        let roles = &self.roles;
        let (rim, surface) =
            (mix_colour(roles.robot, roles.background, fade), mix_colour(roles.surface(), roles.background, fade));
        let radius = self.ruler.card_inset();
        draw_round_card(pen, area, rim, radius);
        let inner = Rect::new(area.x + RIM, area.y + RIM, area.w - 2 * RIM, area.h - 2 * RIM);
        draw_round_card(pen, inner, surface, radius - RIM);
        if area.w > 4 * radius {
            let centre = (area.x as f32 + area.w as f32 / 2.0, area.y as f32 + area.h as f32 / 2.0);
            draw_dots(pen, &CROWN, (centre, area.w as f32 / 11.0), (rim, surface));
        }
    }

    // A card's face in `area`: its rank in the corner, a large suit in the middle and its rule's name at the
    // foot; only the card where it is too narrow, mid-turn, to hold them.
    fn draw_card_face(&self, pen: &mut Pen<'_, '_>, card: Card, area: Rect, full_width: i32) {
        let (roles, ruler) = (&self.roles, &self.ruler);
        let (surface, inset) = (roles.surface(), ruler.card_inset());
        draw_round_card(pen, area, surface, inset);
        if area.w * 3 < full_width * 2 {
            return;
        }
        let ink = if card.suit.is_red() { roles.alert } else { roles.text };
        let scale = if full_width > ruler.width / 2 { 2 } else { 1 };
        pen.text(Some(area), &ruler.heading, (area.x + inset, area.y + inset), card.rank_word(), ink, scale);
        let middle = (area.x as f32 + area.w as f32 / 2.0, area.y as f32 + area.h as f32 / 2.0);
        if card.is_question() {
            draw_dots(pen, &EYES, (middle, area.w as f32 / 13.0), (roles.robot, surface));
        } else {
            draw_dots(pen, suit_dots(card.suit), (middle, area.w as f32 / 12.0), (ink, surface));
        }
        let name = card.rule_name();
        let width = ruler.heading.text_width(name);
        let foot = area.y + area.h - inset - ruler.large();
        pen.text(Some(area), &ruler.heading, (area.x + (area.w - width) / 2, foot), name, roles.text, 1);
    }

    // The hand along the foot, the card the wheel stands on lifted, faded by `fade` and sunk as it fades.
    fn draw_hand(&self, pen: &mut Pen<'_, '_>, (left_count, at): (usize, f32), fade: f32, is_lifted: bool) {
        if fade >= 1.0 || left_count == 0 {
            return;
        }
        let room = self.ruler.under_bar();
        let (width, gap) = (room.w * HAND_CARD / 100, self.ruler.gap as f32);
        let height = width * 7 / 5;
        let centre = self.ruler.width as f32 / 2.0;
        let base = self.ruler.height as f32 - height as f32 * 0.6 + fade * SINK * gap;
        let nearest = round(at);
        // The farthest first, so the nearer stand over them.
        let mut places: Vec<i32> = (-HAND_CARDS..=HAND_CARDS).map(|step| nearest + step).collect();
        places.sort_by(|a, b| (*b as f32 - at).abs().total_cmp(&(*a as f32 - at).abs()));
        for place in places.into_iter().filter(|place| (0..=left_count as i32).contains(place)) {
            let off = place as f32 - at;
            let lift = if is_lifted && place == round(at) { height as f32 * 0.4 } else { 0.0 };
            let x = centre + off * width as f32 * HAND_STEP - width as f32 / 2.0;
            let y = base + off * off * gap * 0.5 - lift - height as f32 / 2.0;
            let area = Rect::new(round(x), round(y), width, height);
            if place == left_count as i32 {
                self.draw_reset_card(pen, area, fade);
            } else {
                self.draw_card_back(pen, area, fade);
            }
        }
    }

    // The card past the hand's last that starts the game over: a plain card with `NEW GAME` on it.
    fn draw_reset_card(&self, pen: &mut Pen<'_, '_>, area: Rect, fade: f32) {
        let (roles, ruler) = (&self.roles, &self.ruler);
        let (rim, surface) = (mix_colour(roles.text_dim, roles.background, fade), roles.background);
        let radius = ruler.card_inset();
        draw_round_card(pen, area, rim, radius);
        let inner = Rect::new(area.x + RIM, area.y + RIM, area.w - 2 * RIM, area.h - 2 * RIM);
        draw_round_card(pen, inner, surface, radius - RIM);
        for (at, word) in ["NEW", "GAME"].into_iter().enumerate() {
            let left = area.x + (area.w - ruler.body.text_width(word)) / 2;
            let top = area.y + area.h / 2 - ruler.small() + at as i32 * ruler.small();
            pen.text(Some(area), &ruler.body, (left, top), word, rim, 1);
        }
    }

    // The kings drawn as four dots at the top of the room, the cards left at its right, and what stands at the
    // table's foot under them while the hand shows.
    fn draw_table(&self, pen: &mut Pen<'_, '_>, (kings, left): (u8, usize), lines: &[String]) {
        let (ruler, roles) = (&self.ruler, &self.roles);
        let room = ruler.under_bar();
        let (top, small) = (room.y + ruler.gap, ruler.small());
        let count = format!("{left} LEFT");
        pen.text(None, &ruler.body, (room.right() - ruler.body.text_width(&count), top), &count, roles.text_dim, 1);
        let step = small as f32;
        for king in 0..4u8 {
            let ink = if king < kings { roles.robot } else { roles.rule };
            let x = room.x as f32 + step / 2.0 + f32::from(king) * step;
            draw_dots(pen, &["X"], ((x, (top + small / 2) as f32), step * 0.6), (ink, roles.background));
        }
        // Each line wraps to the room's width, so many mates or long names never run off the screen.
        let wrapped = lines.iter().flat_map(|line| wrap(line, &ruler.body, room.w));
        for (at, line) in wrapped.enumerate() {
            self.centre_text(pen, (&ruler.body, 1), top + (at as i32 + 1) * (small + ruler.gap), &line, roles.text_dim);
        }
    }

    // A three's card bursting into the robot's eyes: its eyes' dots swirl out from the card's middle and gather
    // large near the top, turning from the mark colour to the text's, as the card fades.
    fn draw_burst(&self, pen: &mut Pen<'_, '_>, since: u64) {
        let (ruler, roles) = (&self.ruler, &self.roles);
        let share = ease(share_of(since, BURST_NS));
        let room = ruler.under_bar();
        let big_width = room.w * BIG_CARD / 100;
        let big_height = big_width * 4 / 3;
        let card_middle =
            (ruler.width as f32 / 2.0, (room.y + ruler.small() * 2 + ruler.gap * 2) as f32 + big_height as f32 / 2.0);
        let fade = (share * 3.0).min(1.0);
        let card_area =
            Rect::new((ruler.width - big_width) / 2, round(card_middle.1) - big_height / 2, big_width, big_height);
        draw_round_card(pen, card_area, mix_colour(roles.surface(), roles.background, fade), ruler.card_inset());
        let (from_step, to_step) = (big_width as f32 / 13.0, room.w as f32 / 11.0);
        let to_middle = (ruler.width as f32 / 2.0, room.y as f32 + room.h as f32 * 0.35);
        let width = 9.0;
        let ink = mix_colour(roles.robot, roles.text, share);
        let radius = mix_step(from_step, to_step, share) * DOT;
        pen.cover(ink, roles.background, |mask| {
            let mut number = 0.0_f32;
            for (row, line) in EYES.iter().enumerate() {
                for (column, _) in line.char_indices().filter(|(_, lit)| *lit == 'X') {
                    let (dx, dy) = (column as f32 - (width - 1.0) / 2.0, row as f32 - 2.0);
                    let from = (card_middle.0 + dx * from_step, card_middle.1 + dy * from_step);
                    let to = (to_middle.0 + dx * to_step, to_middle.1 + dy * to_step);
                    // Each dot swirls out its own way, farthest half way there.
                    let out = sine(share * PI) * SWIRL * to_step;
                    number += 2.399;
                    let (x, y) = (
                        mix_step(from.0, to.0, share) + cosine(number) * out,
                        mix_step(from.1, to.1, share) + sine(number) * out,
                    );
                    mask.outline((0..DOT_POINTS).map(move |point| {
                        let (sine, cosine) = sine_cosine(point as f64 / DOT_POINTS as f64);
                        (x + radius * cosine as f32, y + radius * sine as f32)
                    }));
                }
            }
        });
    }

    pub(super) fn draw_kings_cup(&self, pen: &mut Pen<'_, '_>, now_ns: u64) {
        let (ruler, roles, cup) = (&self.ruler, &self.roles, &self.kings_cup);
        pen.fill(pen.bounds(), roles.background);
        let since = now_ns.saturating_sub(cup.since_ns);
        let foot = ruler.height - ruler.gap - ruler.small();
        let Some(game) = cup.game.as_ref().filter(|_| cup.stage != Stage::Setup) else {
            let middle = ruler.height / 2;
            let count = format!("{}", cup.players);
            self.centre_text(pen, (&ruler.heading, 3), middle - 3 * ruler.large(), &count, roles.text);
            self.centre_text(pen, (&ruler.heading, 1), middle, "PLAYERS", roles.text);
            let hint_top = foot - ruler.small() - ruler.gap;
            self.centre_text(pen, (&ruler.body, 1), hint_top, "OR HOLD AND SAY WHO PLAYS", roles.text_dim);
            return self.centre_text(pen, (&ruler.body, 1), foot, "TURN TO CHOOSE, CLICK TO DEAL", roles.text_dim);
        };
        let at = cup.hand_at(now_ns);
        let card = match cup.stage {
            Stage::Setup => return,
            Stage::Hand => {
                let top = match (cup.is_on_reset(), cup.is_armed) {
                    (true, true) => "CLICK AGAIN TO START OVER",
                    (true, false) => "CLICK FOR A NEW GAME",
                    (false, _) => "PICK A CARD",
                };
                let mut lines = Vec::from([String::from(top)]);
                if !game.mates().is_empty() {
                    let pairs: Vec<String> = game
                        .mates()
                        .iter()
                        .map(|(one, other)| format!("{} + {}", cup.name(*one), cup.name(*other)))
                        .collect();
                    lines.push(String::from("MATES"));
                    lines.extend(pairs);
                }
                if let Some(maker) = game.rule_maker() {
                    lines.push(format!("{}'S RULE STANDS", cup.name(maker)));
                }
                self.draw_table(pen, (game.kings(), game.cards_left()), &lines);
                let fade = 1.0 - ease(share_of(since, FADE_NS));
                return self.draw_hand(pen, (game.cards_left(), at), fade, true);
            }
            Stage::Burst(_) => return self.draw_burst(pen, since),
            Stage::Shown(card) | Stage::Mate(card) | Stage::Over(card) => card,
        };
        self.draw_table(pen, (game.kings(), game.cards_left()), &[]);
        let is_flying = matches!(cup.stage, Stage::Shown(_) | Stage::Over(_));
        let flight = if is_flying { ease(share_of(since, FLIGHT_NS)) } else { 1.0 };
        let fade = if is_flying { ease(share_of(since, FADE_NS)) } else { 1.0 };
        self.draw_hand(pen, (game.cards_left(), at), fade, false);
        // From the hand's lifted card up to the middle, rising over its path and turning over half way.
        let room = ruler.under_bar();
        let (small_width, big_width) = (room.w * HAND_CARD / 100, room.w * BIG_CARD / 100);
        let (small_height, big_height) = (small_width * 7 / 5, big_width * 4 / 3);
        let start = ruler.height as f32 - small_height as f32 * 1.0;
        let end = (room.y + ruler.small() * 2 + ruler.gap * 2) as f32 + big_height as f32 / 2.0;
        let mix = |from: f32, to: f32| from + (to - from) * flight;
        let centre_y = mix(start, end) - sine(flight * PI) * RISE * ruler.gap as f32;
        let (width, height) = (mix(small_width as f32, big_width as f32), mix(small_height as f32, big_height as f32));
        let turned = width * cosine(flight * PI).abs();
        let area = Rect::new(
            round((ruler.width as f32 - turned) / 2.0),
            round(centre_y - height / 2.0),
            round(turned).max(1),
            round(height),
        );
        if flight < 0.5 {
            self.draw_card_back(pen, area, 0.0);
        } else {
            self.draw_card_face(pen, card, area, round(width));
        }
        let under = area.bottom() + ruler.gap;
        let share = ease((since.saturating_sub(FLIGHT_NS)) as f32 / (RULE_NS - FLIGHT_NS) as f32);
        let soft = |colour: Color| if is_flying { mix_colour(roles.background, colour, share) } else { colour };
        let (said, prompt) = match cup.stage {
            Stage::Mate(_) => (format!("MATE: {}", cup.name(cup.mate)), String::from("TURN TO CHOOSE, CLICK TO PAIR")),
            Stage::Over(_) => (String::from("NO CARDS LEFT"), String::from("CLICK FOR A NEW GAME")),
            _ if card.is_king() && game.is_cup_drunk() => {
                (String::from("DRINK THE CUP"), format!("CLICK FOR {}'S TURN", cup.name(game.next())))
            }
            _ if card.is_mate() => (String::new(), String::from("CLICK TO PICK A MATE")),
            _ if card.is_question() => (String::new(), String::from("CLICK FOR THE BOT'S QUESTION")),
            _ => (String::new(), format!("CLICK FOR {}'S TURN", cup.name(game.next()))),
        };
        if said.is_empty() {
            let lines = wrap(card.rule_text(), &ruler.body, room.w);
            for (at, line) in lines.iter().enumerate() {
                let top = under + at as i32 * ruler.small();
                self.centre_text(pen, (&ruler.body, 1), top, line, soft(roles.text_dim));
            }
        } else {
            let ink = if card.is_king() { roles.robot } else { roles.text };
            self.centre_text(pen, (&ruler.heading, 1), under, &said, soft(ink));
        }
        self.centre_text(pen, (&ruler.body, 1), foot, &prompt, soft(roles.text_dim));
    }
}
