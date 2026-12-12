//! Diagnostics for a mistyped function call. An unsupported name written with
//! an argument list must name that function: reporting a parenthesis problem
//! when the parentheses are balanced sends the user to fix what is not wrong.
use rust_decimal::Decimal;
use rustcalc::{
    engine::{self, Expression, Value, Variables},
    i18n::Language,
};
use std::str::FromStr;

fn error_of(expression: &str) -> String {
    match engine::evaluate(expression, Default::default()) {
        Ok(value) => panic!("SETUP: {expression} evaluated to {}", value.text()),
        Err(error) => error.message,
    }
}

#[test]
fn an_unknown_function_called_with_arguments_names_the_function() {
    for (expression, expected) in [
        ("hypot(3; 4)", "Unknown function: hypot"),
        ("pow(2; 3)", "Unknown function: pow"),
        ("log2(8; 2)", "Unknown function: log2"),
        ("average(1; 2; 3)", "Unknown function: average"),
        // The name was typed with a real argument list even without spaces.
        ("atan2(1;2)", "Unknown function: atan2"),
        // Case is folded before the function table is read.
        ("HYPOT(3; 4)", "Unknown function: hypot"),
    ] {
        assert_eq!(error_of(expression), expected, "{expression}");
    }
    // What the Turkish screens show for that diagnostic.
    assert_eq!(
        Language::Turkish.text(error_of("hypot(3; 4)")),
        "Bilinmeyen fonksiyon: hypot"
    );
}

#[test]
fn neighbouring_brackets_keep_their_own_diagnostics() {
    // A single value in brackets still multiplies, so an unknown variable is
    // reported as a name rather than as a function.
    assert_eq!(
        engine::evaluate("foo(1)", Default::default())
            .unwrap_err()
            .message,
        "Unknown name: foo"
    );
    let mut variables = Variables::new();
    variables.insert(
        "rate".to_owned(),
        Value {
            number: Decimal::from_str("5").unwrap(),
            approximate: false,
        },
    );
    let expression = Expression::parse("rate(1 + 2)").unwrap();
    assert_eq!(
        expression
            .eval(&Default::default(), &variables)
            .unwrap()
            .text(),
        "15",
        "a variable next to a value group multiplies"
    );
    assert_eq!(
        engine::evaluate("2(3 + 4)", Default::default())
            .unwrap()
            .text(),
        "14"
    );
    // A bracket that really is unclosed keeps its message, for a known
    // function as well as for an unknown name.
    assert_eq!(error_of("max(1; 2"), "Missing closing parenthesis");
    // An unknown name is named first; the unclosed bracket is secondary.
    assert_eq!(error_of("hypot(3; 4"), "Unknown function: hypot");
    // A known function with the wrong argument count keeps its arity message.
    assert_eq!(error_of("sin(30; 40)"), "Wrong number of arguments for sin");
    assert_eq!(
        engine::evaluate("max(1; 2)", Default::default())
            .unwrap()
            .text(),
        "2"
    );
    // A separator inside a nested value group is still a parenthesis problem.
    assert_eq!(error_of("sqrt((1; 2))"), "Missing closing parenthesis");
}

#[test]
fn control_valid_expressions_are_unchanged() {
    for (expression, expected) in [
        ("sqrt(16)", "4"),
        ("max(1; 2; 3)", "3"),
        ("log(100)", "2"),
        ("round(2.675; 2)", "2.68"),
        ("(1 + 2)(3)", "9"),
        // pi is approximate, so it shows the 15 digits it can vouch for.
        ("2pi", "6.28318530717959"),
    ] {
        assert_eq!(
            engine::evaluate(expression, Default::default())
                .unwrap()
                .text(),
            expected,
            "{expression}"
        );
    }
}
