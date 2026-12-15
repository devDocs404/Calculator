//! How numbers are shown: the decimal mark, digit grouping and a fixed number
//! of decimals. Calculation and storage always use the canonical form with a
//! decimal point (`-1234.5`); only the screen and the clipboard are formatted.
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// Groups digits in threes. A no-break space is unambiguous unlike `.` or `,`,
/// which Calculator reads as decimal marks, and exists in every bundled font.
pub const GROUP_SEPARATOR: char = '\u{A0}';

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecimalMark {
    /// Kept for backward compatibility with older saved notebooks; uses `.`.
    #[default]
    Automatic,
    Point,
    Comma,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NumberStyle {
    pub mark: DecimalMark,
    pub grouping: bool,
    /// Fixed decimals for display, or `None` for every significant digit.
    pub decimals: Option<u32>,
}

impl Default for NumberStyle {
    fn default() -> Self {
        Self {
            mark: DecimalMark::Automatic,
            grouping: true,
            decimals: None,
        }
    }
}

impl NumberStyle {
    pub fn comma(self) -> bool {
        matches!(self.mark, DecimalMark::Comma)
    }

    /// A canonical number as shown on screen. Text that is not a number (an
    /// error) is returned unchanged.
    pub fn show(self, canonical: &str) -> String {
        self.render(canonical, self.grouping)
    }

    /// The text placed on the clipboard: every digit with the chosen decimal
    /// mark and no grouping, so it pastes back into Calculator and spreadsheets
    /// without losing what fixed decimals hide.
    pub fn copy(self, canonical: &str) -> String {
        Self {
            decimals: None,
            ..self
        }
        .render(canonical, false)
    }

    fn render(self, canonical: &str, grouping: bool) -> String {
        let Ok(mut number) = Decimal::from_str(canonical.trim()) else {
            return canonical.to_owned();
        };
        if let Some(decimals) = self.decimals {
            number =
                number.round_dp_with_strategy(decimals, RoundingStrategy::MidpointAwayFromZero);
            number.rescale(decimals);
        } else {
            number = number.normalize();
        }
        let text = number.to_string();
        let (sign, digits) = match text.strip_prefix('-') {
            // Rounding can leave "-0.00"; a zero has no sign.
            Some(rest) if rest.chars().any(|c| matches!(c, '1'..='9')) => ("-", rest),
            Some(rest) => ("", rest),
            None => ("", text.as_str()),
        };
        let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
        let mut out = String::from(sign);
        for (i, digit) in whole.chars().enumerate() {
            if grouping && i > 0 && (whole.len() - i) % 3 == 0 {
                out.push(GROUP_SEPARATOR);
            }
            out.push(digit);
        }
        if !fraction.is_empty() {
            out.push(if self.comma() { ',' } else { '.' });
            out.push_str(fraction);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(mark: DecimalMark, grouping: bool, decimals: Option<u32>) -> NumberStyle {
        NumberStyle {
            mark,
            grouping,
            decimals,
        }
    }

    #[test]
    fn grouping_and_marks_follow_the_style() {
        let auto = NumberStyle::default();
        assert_eq!(auto.show("1234567.891"), "1\u{A0}234\u{A0}567.891");
        assert_eq!(auto.show("-1234"), "-1\u{A0}234");
        assert_eq!(auto.show("999"), "999");
        assert_eq!(auto.show("2.500"), "2.5");
        let point = style(DecimalMark::Point, false, None);
        assert_eq!(point.show("1234.5"), "1234.5");
        let comma = style(DecimalMark::Comma, false, None);
        assert_eq!(comma.show("1234.5"), "1234,5");
        let grouped_comma = style(DecimalMark::Comma, true, None);
        assert_eq!(grouped_comma.show("1234567.891"), "1\u{A0}234\u{A0}567,891");
    }

    #[test]
    fn fixed_decimals_round_half_up_and_pad() {
        let two = style(DecimalMark::Point, true, Some(2));
        assert_eq!(two.show("3"), "3.00");
        assert_eq!(two.show("2.675"), "2.68");
        assert_eq!(two.show("-0.001"), "0.00");
        assert_eq!(two.show("1234.5"), "1\u{A0}234.50");
        let none = style(DecimalMark::Point, false, Some(0));
        assert_eq!(none.show("2.5"), "3");
    }

    #[test]
    fn copies_are_ungrouped_and_parse_back() {
        let comma = style(DecimalMark::Comma, true, None);
        let copied = comma.copy("1234567.25");
        assert_eq!(copied, "1234567,25");
        let back = crate::engine::evaluate(&copied, Default::default()).unwrap();
        assert_eq!(back.text(), "1234567.25");
        // Fixed decimals shape the screen, never the copy.
        let rounded = style(DecimalMark::Point, true, Some(0));
        assert_eq!(rounded.show("0.3333"), "0");
        assert_eq!(rounded.copy("0.3333"), "0.3333");
        // What is shown, grouping included, also parses back.
        let shown = comma.show("2469135.5");
        let back = crate::engine::evaluate(&shown, Default::default()).unwrap();
        assert_eq!(back.text(), "2469135.5");
    }

    #[test]
    fn text_that_is_not_a_number_is_unchanged() {
        let auto = NumberStyle::default();
        assert_eq!(auto.show("Invalid date"), "Invalid date");
        assert_eq!(auto.show(""), "");
    }
}
