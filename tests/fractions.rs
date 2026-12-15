//! The fraction shown under a result must be *equal* to it: exact for exact
//! values (CHANGELOG "exact for exact results and within 15 digits for
//! approximate ones", docs/USER_GUIDE.md "0.125 shows = 1/8").

use calculator::engine::{Angle, Context, Value, fraction};
use rust_decimal::Decimal;
use std::str::FromStr;

fn exact(text: &str) -> Value {
    Value::exact(Decimal::from_str(text).unwrap())
}

fn value(expression: &str) -> Value {
    calculator::engine::evaluate(
        expression,
        Context {
            angle: Angle::Degrees,
            ..Default::default()
        },
    )
    .unwrap_or_else(|error| panic!("{expression}: {error}"))
}

#[test]
fn an_exact_value_only_shows_a_fraction_that_really_equals_it() {
    // A fraction whose expansion never ends cannot equal a stored 28-place
    // decimal: those rounded digits are not the fraction.
    for text in [
        "0.3333333333333333333333333333",
        "0.1666666666666666666666666667",
        "0.1428571428571428571428571429",
        "0.142857142857",
    ] {
        assert_eq!(
            fraction(exact(text), 1000),
            None,
            "{text} is not equal to any fraction with a denominator up to 1000"
        );
    }
    // Fractions that end are shown, including negatives and improper values.
    for (text, expected) in [
        ("0.125", (1, 8)),
        ("0.16", (4, 25)),
        ("1.25", (5, 4)),
        ("-0.5", (-1, 2)),
        ("0.0625", (1, 16)),
        ("2.75", (11, 4)),
    ] {
        assert_eq!(fraction(exact(text), 1000), Some(expected), "{text}");
    }
    // Whole numbers and empty results have no fraction to show.
    assert_eq!(fraction(exact("2"), 1000), None);
    assert_eq!(fraction(exact("0"), 1000), None);
    // The denominator bound still applies to terminating fractions.
    assert_eq!(fraction(exact("0.125"), 7), None, "1/8 needs denominator 8");
    assert_eq!(fraction(exact("0.125"), 8), Some((1, 8)));
}

#[test]
fn an_approximate_value_keeps_its_fraction_within_the_trustworthy_digits() {
    // 1/3 never ends, so it is approximate and matched on 15 digits.
    let third = value("1/3");
    assert!(third.approximate, "SETUP BROKEN: 1/3 is not exact");
    assert_eq!(fraction(third, 1000), Some((1, 3)));
    // The documented improper example 5/3, and the mixed-number source value.
    assert_eq!(fraction(value("5/3"), 1000), Some((5, 3)));
    // sqrt(2) has no small-denominator fraction at all.
    assert_eq!(fraction(value("sqrt(2)"), 1000), None);
    // The digits the engine keeps for an approximate value still read the same
    // as the exact value they were rounded from, marker aside.
    assert_eq!(fraction(value("1/8"), 1000), Some((1, 8)), "1/8 ends");
}
