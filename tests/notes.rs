use calculator::{
    model::Notebook,
    notes::{
        Line::{self, *},
        Rates, evaluate,
    },
};

fn lines(text: &str) -> Vec<Line> {
    let mut book = Notebook::default();
    book.numbers.grouping = false;
    let rates = Rates::parse(r#"{"base":"EUR","date":"2025-03-10","rates":{"USD":1.25,"TRY":50}}"#)
        .unwrap();
    evaluate(text, &book, &rates)
}

#[test]
fn notes_keep_comments_blank_lines_and_errors_aligned() {
    let result =
        lines("Trip budget\r\n# 12+1\n\nprice = 100 + 10% // fee\nprice*2\n1/0\nans + 1\n");
    assert_eq!(
        result,
        [
            Note,
            Note,
            Note,
            Result("110".into()),
            Result("220".into()),
            Error("Division by zero is undefined".into()),
            Result("221".into()),
            Note
        ]
    );
    assert!(matches!(lines("price*2").first(), Some(Error(_))));
}

#[test]
fn notes_convert_both_ways_and_recalculate_expressions() {
    assert_eq!(
        lines(
            "500 usd to try\nans TRY TO usd\n(5 + 5) eur to USD\n36 km/h to m/s\n32 F to C\nsqrt(81)"
        ),
        [
            Result("≈ 20000.00 TRY".into()),
            Result("≈ 500.00 USD".into()),
            Result("≈ 12.50 USD".into()),
            Result("10 m/s".into()),
            Result("0 °C".into()),
            Result("9".into())
        ]
    );
    assert!(
        lines("1 kg to km\n100 usd to xyz")
            .iter()
            .all(|x| matches!(x, Error(_)))
    );
}

#[test]
fn notes_use_bundled_rates_on_invalid_cache_and_never_commit() {
    let mut book = Notebook::default();
    book.calculate("a = 3").unwrap();
    let rates = Rates::load(Some("bad json"));
    let results = evaluate("a = 500 usd to try\na+1", &book, &rates);
    assert!(matches!(&results[0], Result(s) if s.ends_with(" TRY")));
    assert_eq!(book.variables["a"].value, "3");
    assert_eq!(book.answer, "3");
    assert_eq!(book.entries.len(), 1);
    assert!(
        Rates::parse(r#"{"base":"EUR","date":"2025-03-10","rates":{"USD":0,"TRY":50}}"#).is_none()
    );
}
