//! The day's guided check-in, written by the robot about its owner.

use crate::base::time::{Moment, SECONDS_PER_HOUR, next_of_day};
use crate::domain::paper::sheet::HEAD_END;
use alloc::format;
use alloc::string::String;

const CHECK_IN: &str = include_str!("../../../assets/chat/journal.txt");

/// The answer once the day's entry is saved.
pub const SAVED: &str = "Saved as today's journal entry.";

/// The log line of the reminder that wakes the device.
pub const RINGS_LINE: &str = "wake: the journal's reminder rings";

/// The local time of the next reminder after a local time; none while it is off.
pub(crate) fn next_reminder(hour: Option<u8>, local: u64) -> Option<u64> {
    Some(next_of_day(local, u64::from(hour?) * SECONDS_PER_HOUR))
}

/// The check-in's instructions, with `existing` (today's entry, where a check-in already wrote one) folded in rather than lost.
pub(super) fn to_instructions(existing: &str) -> String {
    let fold = if existing.trim().is_empty() {
        String::new()
    } else {
        format!(
            " Today already has an entry from an earlier check-in; fold what it holds into the new one rather than losing it:\n\n{}",
            existing.trim()
        )
    };
    CHECK_IN.trim().replace("{ENTRY}", &fold)
}

/// The entry's file, with the heading every Markdown file of the device starts with.
pub fn to_file(moment: &Moment, text: &str) -> String {
    format!(
        "# Journal of {}\n\nThe robot's check-in with its owner that day, in its own words.\n{HEAD_END}\n{}\n",
        moment.to_date_words(true, true),
        text.trim()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::paper::sheet;

    const NOW: u64 = 1_792_159_320;

    #[test]
    fn entry_file_text() {
        let text =
            " ## Day\n\nQuiet day, a little rain.\n\n## Highlights\n\n- Walked by the river.\n\n## Mood\n\nContent.\n ";
        let file = to_file(&Moment::from_seconds(NOW), text);
        assert_eq!(
            file,
            "# Journal of Friday 16 October 2026\n\nThe robot's check-in with its owner that day, in its own words.\n\n---\n\n## Day\n\nQuiet day, a little rain.\n\n## Highlights\n\n- Walked by the river.\n\n## Mood\n\nContent.\n"
        );
        assert_eq!(sheet::body(&file), text.trim());
    }

    #[test]
    fn check_in_instructions_fold_existing() {
        let fresh = to_instructions("");
        assert!(!fresh.contains('{') && fresh.contains("write_journal"), "{fresh}");
        assert!(!fresh.contains("fold"), "{fresh}");
        let folded = to_instructions(" ## Day\n\nQuiet day. ");
        assert!(
            folded.contains("fold what it holds into the new one rather than losing it:\n\n## Day\n\nQuiet day."),
            "{folded}"
        );
    }

    #[test]
    fn reminder_hour() {
        let at = |day: u8, hour: u8, minute: u8| {
            Moment { year: 2026, month: 10, day, weekday: 0, hour, minute, second: 30 }.to_seconds()
        };
        assert_eq!(
            (next_reminder(Some(20), at(13, 19, 59)), next_reminder(Some(20), at(13, 20, 0))),
            (Some(at(13, 20, 0) - 30), Some(at(14, 20, 0) - 30)),
            "the next time the clock shows the hour, today or tomorrow"
        );
        assert_eq!(next_reminder(None, at(13, 20, 0)), None, "off rings never");
    }
}
