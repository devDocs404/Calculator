//! The Formulas workspace rounds a result once, at the place it shows: either
//! the fixed number of decimals chosen in Settings, or the documented ten
//! decimals when every digit is shown.

use calculator::{
    engine::Value,
    formulas::{Format, format},
    numfmt::{DecimalMark, NumberStyle},
};
use rust_decimal::Decimal;
use std::str::FromStr;

fn number(text: &str) -> Value {
    Value::exact(Decimal::from_str(text).unwrap())
}

fn shown(value: Value, kind: Format, decimals: Option<u32>) -> String {
    let style = NumberStyle {
        mark: DecimalMark::Point,
        grouping: false,
        decimals,
    };
    format(value, kind, style).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn fixed_decimals_round_once_at_the_shown_place() {
    for (text, decimals, expected) in [
        ("0.44999999995", 1u32, "0.4"),
        ("0.12499999995", 2, "0.12"),
        ("2.44999999995", 1, "2.4"),
        ("2.49999999995", 0, "2"),
        ("0.04999999995", 1, "0.0"),
    ] {
        assert_eq!(
            shown(number(text), Format::Number, Some(decimals)),
            expected,
            "{text} at {decimals} fixed decimals"
        );
    }
    for text in ["0.12499999995", "0.125", "1234.565"] {
        assert_eq!(
            shown(number(text), Format::Number, Some(2)),
            shown(number(text), Format::Money, None),
            "{text}"
        );
    }
    assert_eq!(shown(number("0.45"), Format::Number, Some(1)), "0.5");
    assert_eq!(shown(number("-0.005"), Format::Number, Some(2)), "-0.01");
}

#[test]
fn every_digit_keeps_the_documented_ten_decimal_cap() {
    assert_eq!(
        shown(number("0.12499999995"), Format::Number, None),
        "0.125"
    );
    assert_eq!(
        shown(number("1234.5678"), Format::Number, None),
        "1234.5678"
    );
    assert_eq!(
        shown(number("0.123456789012345"), Format::Number, None),
        "0.123456789"
    );
    assert_eq!(
        shown(number("0.12499999995"), Format::Number, Some(10)),
        "0.1250000000"
    );
}

#[test]
fn the_approximation_marker_and_style_survive_the_single_rounding() {
    let approx = Value {
        number: Decimal::from_str("0.44999999995").unwrap(),
        approximate: true,
    };
    assert_eq!(shown(approx, Format::Number, Some(1)), "≈ 0.4");
    let style = NumberStyle {
        mark: DecimalMark::Comma,
        grouping: true,
        decimals: Some(2),
    };
    assert_eq!(
        format(number("1234567.895"), Format::Number, style).unwrap(),
        "1\u{A0}234\u{A0}567,90"
    );
    assert_eq!(shown(number("12.345"), Format::Percent, Some(2)), "12.35%");
}
