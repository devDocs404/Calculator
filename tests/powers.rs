//! A power with a negative exponent divides before multiplying, so it obeys the
//! same exactness contract as the `/` operator (see
//! `unending_divisions_are_approximate_and_settle_before_rounding`).

use calculator::{
    engine::{Context, Value, evaluate},
    model::Notebook,
};

fn result(expression: &str) -> String {
    value(expression).text()
}

fn value(expression: &str) -> Value {
    evaluate(expression, Context::default()).unwrap_or_else(|error| panic!("{expression}: {error}"))
}

#[test]
fn a_non_terminating_reciprocal_power_is_marked_approximate() {
    // `3^-1` is `1/3`: no finite decimal expansion, so only the 15 digits
    // Calculator can vouch for are shown and the value settles like the division.
    assert!(
        value("3^-1").approximate,
        "3^-1 has no finite decimal expansion"
    );
    assert_eq!(result("3^-1"), "0.333333333333333");
    assert_eq!(result("3^-1"), result("1/3"));
    assert_eq!(result("3^-1*3"), "1");
    assert_eq!(result("floor(3^-1*3)"), "1");
    assert_eq!(result("3^-1 == 1/3"), "1");
    assert!(
        value("(-3)^-1").approximate,
        "a negative base does not make the division end"
    );
    assert_eq!(result("(-3)^-1"), "-0.333333333333333");
    assert_eq!(result("6^-1"), result("1/6"));
    // A power reads exactly like the division it performs, marker included.
    assert_eq!(value("1.5^-1").approximate, value("1/1.5").approximate);
    assert_eq!(result("1.5^-1"), result("1/1.5"));

    // The marker is stored, so history and `ans` keep behaving.
    let mut notebook = Notebook::default();
    notebook.calculate("3^-1").unwrap();
    assert!(notebook.entries.last().unwrap().approximate);
    assert_eq!(notebook.calculate("ans*3").unwrap().text(), "1");
}

#[test]
fn a_reciprocal_that_ends_stays_exact() {
    for (expression, expected) in [
        ("2^-3", "0.125"),
        ("10^-2", "0.01"),
        ("4^-1", "0.25"),
        ("0.001^-1", "1000"),
        ("0.5^-30", "1073741824"),
        ("2^-1*4", "2"),
    ] {
        assert!(
            !value(expression).approximate,
            "{expression} is a division that ends"
        );
        assert_eq!(result(expression), expected, "{expression}");
    }
}

#[test]
fn undefined_powers_are_still_rejected() {
    assert!(
        evaluate("0^-1", Context::default()).is_err(),
        "the reciprocal of zero stays undefined"
    );
}
