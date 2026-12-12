//! How a stored calculation is shown in the history panel. Kept apart from the
//! panel's widget building so these display rules can be tested directly.
use rustcalc::{dates, i18n::Language};

/// The time a history entry shows under its result: docs/USER_GUIDE.md “each
/// entry shows the time it was calculated” and the Turkish guide
/// “hesaplandıkları saatle birlikte”. It uses the same local frame as the day
/// heading above it, so an entry always reads next to its own day.
pub(super) fn time(timestamp: u64, offset: i64) -> String {
    dates::local_time(timestamp, offset)
}

/// A history panel's day heading: docs/USER_GUIDE.md lists entries “under
/// **Today**, **Yesterday** or date headings” and the Turkish guide “**Bugün**,
/// **Dün** veya tarih başlıkları altında”. Anything else, a future day included,
/// stays the plain date in the language's own order.
pub(super) fn day_heading(day: i64, today: i64, language: Language) -> String {
    match today.checked_sub(day) {
        Some(0) => language.text("Today"),
        Some(1) => language.text("Yesterday"),
        _ => dates::format(day, language == Language::Turkish),
    }
}

#[cfg(test)]
mod tests {
    use super::{day_heading, time};
    use rustcalc::{dates, i18n::Language};

    const EN: Language = Language::English;
    const TR: Language = Language::Turkish;

    /// Contract: both shipped guides promise the calculation time on every
    /// entry, and the pre-0.9.0 row rendered exactly this (`dfbd02f~1:src/ui.rs`
    /// asserted `DEG · 14:32`); the library function it needs had no caller.
    #[test]
    fn an_entry_shows_the_time_it_was_calculated() {
        // 2026-10-21 23:30 UTC, the instant src/dates.rs already pins, so no
        // assertion here depends on the clock or the machine's zone.
        assert_eq!(
            time(1_792_625_400, 0),
            "23:30",
            "SETUP BROKEN: local_time must render the given instant"
        );
        assert_eq!(
            time(1_792_625_400, 3 * 3600),
            "02:30",
            "the row shows the local time, not UTC"
        );
        assert_eq!(
            time(1_792_625_400, -5 * 3600),
            "18:30",
            "a west-of-UTC offset is still the local time"
        );
        assert_eq!(
            time(1_792_625_400 + 60, 0),
            "23:31",
            "minutes are shown, so entries within one day stay distinguishable"
        );
        assert_eq!(
            time(1_792_625_400 + 59, 0),
            "23:30",
            "seconds are not shown, so a sub-minute gap does not read as a new entry"
        );
    }

    /// Contract: docs/USER_GUIDE.md “under **Today**, **Yesterday** or date
    /// headings” and the Turkish guide “**Bugün**, **Dün** veya tarih
    /// başlıkları altında”; `dfbd02f~1:src/ui.rs` matched `today - day` on 0 and
    /// 1 and shipped “Yesterday”: “Dün” in both catalogues.
    #[test]
    fn a_day_heading_names_today_and_yesterday() {
        let today = dates::from_ymd(2026, 10, 21).unwrap();
        // Control: any older day is a date, which is all the panel does today.
        assert_eq!(
            day_heading(today - 2, today, EN),
            "2026-10-19",
            "SETUP BROKEN: an older day keeps the ISO date"
        );
        assert_eq!(
            day_heading(today - 2, today, TR),
            "19.10.2026",
            "SETUP BROKEN: an older day follows the language's date order"
        );
        assert_eq!(day_heading(today, today, EN), "Today", "today's own day");
        assert_eq!(
            day_heading(today - 1, today, EN),
            "Yesterday",
            "the day before today"
        );
        assert_eq!(day_heading(today, today, TR), "Bugün", "Türkçe başlık");
        assert_eq!(
            day_heading(today - 1, today, TR),
            "Dün",
            "Türkçe düne başlık, kataloğa yazılmıştı"
        );
    }
}
