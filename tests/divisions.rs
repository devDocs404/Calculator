//! Divisions whose decimal expansion never ends must carry the approximation
//! marker, even when a rounded quotient multiplies back onto the dividend, and
//! divisions that do end inside the 28 stored places must stay exact.

use calculator::engine::{Context, Value, evaluate};

fn value(expression: &str) -> Value {
    evaluate(expression, Context::default()).unwrap_or_else(|error| panic!("{expression}: {error}"))
}

fn result(expression: &str) -> String {
    value(expression).text()
}

#[test]
fn a_division_that_never_ends_is_approximate_however_the_divisor_is_scaled() {
    // The rounded quotient of these times the divisor rounds straight back onto
    // the dividend, which is not proof that the expansion ended.
    for (expression, expected) in [
        ("1/1.5", "0.666666666666667"),
        ("1/1.2", "0.833333333333333"),
        ("5/1.5", "3.33333333333333"),
        ("1/0.3", "3.33333333333333"),
    ] {
        assert!(value(expression).approximate, "{expression} never ends");
        assert_eq!(result(expression), expected, "{expression}");
    }
    assert_eq!(
        result("1/1.5"),
        result("2/3"),
        "the same value reads the same"
    );

    // Like `1/3*3`, the value settles back onto the dividend.
    assert_eq!(result("1/1.5*1.5"), "1");
    assert_eq!(result("1/1.2*1.2"), "1");
    assert_eq!(result("5/1.5*1.5"), "5");
    assert_eq!(result("1/1.5*1.5 == 1"), "1");

    // Only the claim changes: every stored digit is still kept for `ans`.
    assert_eq!(
        value("1/1.5").exact_text(),
        "0.6666666666666666666666666667".to_string()
    );
    assert_eq!(result("floor(1/1.5*1.5)"), "1");
}

#[test]
fn a_division_that_ends_inside_the_stored_scale_stays_exact() {
    for (expression, expected) in [
        ("10/4", "2.5"),
        ("1/8", "0.125"),
        ("24/4/2", "3"),
        ("100/10%", "1000"),
        ("1/2.5", "0.4"),
        ("1/0.001", "1000"),
        ("0/1.5", "0"),
        // 2^-28 needs exactly the 28 places that are stored: 0.0000000037252902984619140625.
        ("1/268435456", "0.0000000037252902984619140625"),
    ] {
        assert!(
            !value(expression).approximate,
            "{expression} is a division that ends"
        );
        assert_eq!(result(expression), expected, "{expression}");
    }
    // One place deeper than the stored scale cannot be exact.
    assert!(
        value("1/536870912").approximate,
        "2^-29 needs 29 decimal places"
    );
}

#[test]
fn averages_use_the_same_exactness_test() {
    assert!(!value("avg(1;2;3)").approximate, "6/3 ends");
    assert_eq!(result("avg(1;2;3)"), "2");
    assert!(value("avg(1;1;2)").approximate, "4/3 never ends");
    assert!(!value("avg(1;1;1;1;1)").approximate, "5/5 ends");
    assert!(
        value("avg(1;1;1;1;1)/1.5").approximate,
        "the mean divided by 1.5 never ends"
    );
    assert_eq!(result("avg(1;1;1;1;1)/1.5"), "0.666666666666667");
    // A divisor of one is always exact, and the scale of the dividend survives.
    assert!(
        !value("1.5/1").approximate,
        "dividing by one changes nothing"
    );
    assert_eq!(result("1.5/1"), "1.5");
    assert!(!value("0.75/0.25").approximate, "3/1 in scaled form ends");
    assert_eq!(result("0.75/0.25"), "3");
}
