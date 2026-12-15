//! How a stored calculation is shown in the history panel.
use calculator::dates;

/// The time a history entry shows under its result, in the same local frame
/// as the day heading above it.
pub(super) fn time(timestamp: u64, offset: i64) -> String {
    dates::local_time(timestamp, offset)
}

/// A history panel's day heading: **Today**, **Yesterday**, or ISO date.
pub(super) fn day_heading(day: i64, today: i64) -> String {
    match today.checked_sub(day) {
        Some(0) => "Today".into(),
        Some(1) => "Yesterday".into(),
        _ => dates::format(day),
    }
}

#[cfg(test)]
mod tests {
    use super::{day_heading, time};
    use calculator::dates;

    #[test]
    fn an_entry_shows_the_time_it_was_calculated() {
        assert_eq!(time(1_792_625_400, 0), "23:30");
        assert_eq!(time(1_792_625_400, 3 * 3600), "02:30");
        assert_eq!(time(1_792_625_400, -5 * 3600), "18:30");
        assert_eq!(time(1_792_625_400 + 60, 0), "23:31");
        assert_eq!(time(1_792_625_400 + 59, 0), "23:30");
    }

    #[test]
    fn a_day_heading_names_today_and_yesterday() {
        let today = dates::from_ymd(2026, 10, 21).unwrap();
        assert_eq!(day_heading(today - 2, today), "2026-10-19");
        assert_eq!(day_heading(today, today), "Today");
        assert_eq!(day_heading(today - 1, today), "Yesterday");
    }
}
