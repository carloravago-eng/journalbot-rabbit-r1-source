//! A message as the model gets it.

use super::InputKind;
use crate::base::time::Moment;
use alloc::format;
use alloc::string::String;
use core::fmt::Write;

/// The stamp a message begins with: `[Friday 16 October 2026, 14:02, Vienna, spoken]`.
pub fn to_stamp(local: u64, city: Option<&str>, kind: Option<InputKind>) -> String {
    let now = Moment::from_seconds(local);
    let mut stamp = format!("[{}, {}", now.to_date_words(true, true), now.to_time_text());
    if let Some(city) = city.map(str::trim).filter(|city| !city.is_empty()) {
        let _ = write!(stamp, ", {city}");
    }
    stamp.push_str(match kind {
        Some(InputKind::Voice) => ", spoken]",
        Some(InputKind::Text) => ", typed]",
        None => "]",
    });
    stamp
}

pub(super) fn to_heard_part(passages: &[String], heard_count: usize) -> Option<String> {
    (heard_count < passages.len()).then(|| passages[..heard_count].join(" "))
}

fn last_sentence(text: &str) -> &str {
    let parts = text.rsplit(['.', '!', '?']).map(str::trim);
    parts.into_iter().find(|part| !part.is_empty()).unwrap_or(text)
}

/// A message for the model: its stamp, the heard part of the last reply, and its words.
pub fn to_message(stamp: &str, heard: Option<&str>, words: &str) -> String {
    let words = words.trim();
    match heard.map(str::trim) {
        None => format!("{stamp} {words}"),
        Some("") => format!("{stamp} [The user cut your last reply short before a word of it was heard.] {words}"),
        Some(heard) => format!(
            "{stamp} [The user cut your last reply short: the last they heard of it was \"{}\".] {words}",
            last_sentence(heard)
        ),
    }
}

/// The message a game has the robot speak first with: what it is told, after the stamp.
pub fn to_game_message(stamp: &str, told: &str) -> String {
    format!("{stamp} {told}")
}

/// What a message said while King's Cup is set up tells the model.
pub(crate) const KINGS_CUP_SETUP_NOTE: &str = "[The user is setting up King's Cup, the drinking game, on the device right now. Any names they say are the players, in the order they sit: call start_kings_cup with them at once, without asking which game or whether they are sure.]";

/// What a message said while King's Cup is played tells the model.
pub(crate) const KINGS_CUP_NOTE: &str = "[The user is in the middle of a game of King's Cup on the device. Names they say now are answers or choices in the game, not new players: call start_kings_cup only when they ask for a new game, with the same players unless they name others.]";

/// A message with what the screen that showed tells of where the user was, where it tells anything.
pub fn with_note(message: String, note: Option<&str>) -> String {
    match note {
        Some(note) => format!("{message} {note}"),
        None => message,
    }
}

/// The message of the robot's first wake.
pub fn to_wake_message(stamp: &str) -> String {
    format!("{stamp} [You have just been switched on for the first time. Nobody has said anything yet: speak first.]")
}

/// The message that opens the day's guided check-in.
pub fn to_journal_message(stamp: &str) -> String {
    format!(
        "{stamp} [The owner opened the journal. Nobody has said anything yet: begin the check-in with its first question.]"
    )
}

/// A message with the photo that goes with it: as the request sends it, and as the thread keeps it, the photo no longer with it.
pub fn to_shown_messages(message: &str) -> (String, String) {
    let sent = format!("{message} [With this message, a photo the user took with the device's camera.]");
    let kept = format!("{sent} [You saw it in that turn and no longer see it.]");
    (sent, kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_792_159_320;

    #[test]
    fn note_follows_message() {
        assert_eq!(
            with_note(String::from("[x] Carlo and Mia."), Some(KINGS_CUP_NOTE)),
            format!("[x] Carlo and Mia. {KINGS_CUP_NOTE}")
        );
        assert_eq!(with_note(String::from("[x] Hi."), None), "[x] Hi.");
    }

    #[test]
    fn stamp_and_message() {
        let spoken = to_stamp(NOW, Some(" Vienna "), Some(InputKind::Voice));
        assert_eq!(spoken, "[Friday 16 October 2026, 14:02, Vienna, spoken]");
        assert_eq!(to_stamp(NOW + 59, None, Some(InputKind::Text)), "[Friday 16 October 2026, 14:02, typed]");
        assert_eq!(
            to_message(&spoken, None, " Und morgen? "),
            "[Friday 16 October 2026, 14:02, Vienna, spoken] Und morgen?"
        );
        assert_eq!(
            to_message(&spoken, Some("Regen ab Mittag. Nimm den Schirm, sonst"), "Stopp."),
            "[Friday 16 October 2026, 14:02, Vienna, spoken] [The user cut your last reply short: the last they heard of it was \"Nimm den Schirm, sonst\".] Stopp."
        );
        assert!(to_message(&spoken, Some(""), "Stopp.").contains("before a word of it was heard.] Stopp."));
        assert!(
            to_wake_message(&to_stamp(NOW, None, None))
                .starts_with("[Friday 16 October 2026, 14:02] [You have just been switched on")
        );
        assert!(
            to_journal_message(&to_stamp(NOW, None, None))
                .starts_with("[Friday 16 October 2026, 14:02] [The owner opened the journal.")
        );
    }

    #[test]
    fn heard_part_ends_at_passage() {
        let passages = [String::from("Ja."), String::from("Regen ab Mittag.")];
        assert_eq!(to_heard_part(&[], 0), None);
        assert_eq!(to_heard_part(&passages, 0).as_deref(), Some(""));
        assert_eq!(to_heard_part(&passages, 1).as_deref(), Some("Ja."));
        assert_eq!((to_heard_part(&passages, 2), to_heard_part(&passages, 5)), (None, None));
    }

    #[test]
    fn shown_photo_told() {
        let (sent, kept) = to_shown_messages("[Friday] Was ist das?");
        assert_eq!(sent, "[Friday] Was ist das? [With this message, a photo the user took with the device's camera.]");
        assert_eq!(kept, format!("{sent} [You saw it in that turn and no longer see it.]"));
    }
}
