//! What the history panel's **Export CSV** button saves
//! (`src/ui/calculator.rs`, `HistoryFile::Csv` => `Notebook::export_csv`).
//! Release 0.9.0 renamed "Export as text" to "Export CSV", kept the `.csv`
//! filter and the `Calculator-history.csv` name, but went on writing the human
//! readable text, so every saved `.csv` was one undelimited column — a red run
//! recorded the shipped payload as `"2+3 = 5 [DEG]\n…"`.
use calculator::{
    engine::Angle,
    model::{Entry, Notebook},
};

fn book() -> Notebook {
    let mut book = Notebook::default();
    book.calculate("2+3").unwrap();
    book.calculate("sqrt(2)").unwrap();
    book.calculate("7/2").unwrap();
    book
}

/// One record per entry, canonical numbers, no display decoration.
#[test]
fn export_csv_is_a_delimited_table_of_the_stored_entries() {
    let book = book();
    let csv = book.export_csv();
    let lines: Vec<&str> = csv.strip_suffix("\r\n").unwrap().split("\r\n").collect();
    assert_eq!(lines[0], "expression,result,approximate,angle");
    assert_eq!(lines.len(), book.entries.len() + 1);
    for (line, entry) in lines[1..].iter().zip(&book.entries) {
        let fields: Vec<&str> = line.split(',').collect();
        assert_eq!(fields.len(), 4, "{line}");
        assert_eq!(fields[0], entry.expression);
        // The stored digits, with a point and no grouping: not the rounded
        // `≈ 1.4142135623731` the panel shows.
        assert_eq!(fields[1], entry.result);
        assert_eq!(fields[2], if entry.approximate { "1" } else { "0" });
        assert_eq!(
            fields[3],
            if entry.angle == Angle::Degrees {
                "DEG"
            } else {
                "RAD"
            }
        );
    }
    // The marker and the angle mode are still carried, just as data.
    assert!(lines[2].ends_with(",1,DEG"), "{}", lines[2]);
    assert!(lines[1].ends_with(",0,DEG"), "{}", lines[1]);
}

/// The defect was the CSV action reusing the text writer, so the two must not
/// collapse into each other again; the text format itself is unchanged.
#[test]
fn export_csv_is_not_the_readable_text_export() {
    let book = book();
    let csv = book.export_csv();
    assert_ne!(csv, book.export());
    assert!(
        book.export() == "2+3 = 5 [DEG]\nsqrt(2) = ≈ 1.4142135623731 [DEG]\n7/2 = 3.5 [DEG]\n",
        "the text export keeps its shape: {:?}",
        book.export()
    );
}

/// An expression is stored as typed, and an imported backup may carry commas
/// and quotes; those must not split or shift a record (RFC 4180).
#[test]
fn fields_that_need_it_are_quoted_and_escaped() {
    let mut book = Notebook::default();
    book.entries.push(Entry {
        expression: "max(1, 2)".into(),
        result: "2".into(),
        approximate: false,
        angle: Angle::Degrees,
        pinned: false,
        timestamp: 1,
    });
    book.entries.push(Entry {
        expression: "a \"quote\"".into(),
        result: "1".into(),
        approximate: true,
        angle: Angle::Radians,
        pinned: false,
        timestamp: 2,
    });
    let lines: Vec<String> = book
        .export_csv()
        .strip_suffix("\r\n")
        .unwrap()
        .split("\r\n")
        .skip(1)
        .map(str::to_owned)
        .collect();
    assert_eq!(lines[0], "\"max(1, 2)\",2,0,DEG");
    assert_eq!(lines[1], "\"a \"\"quote\"\"\",1,1,RAD");
    // The fields after a comma- or quote-bearing expression stay in place.
    assert!(lines[0].ends_with(",2,0,DEG"), "{}", lines[0]);
    assert!(lines[1].ends_with(",1,1,RAD"), "{}", lines[1]);
}

/// Empty history still yields a readable file, and every record ends CRLF.
#[test]
fn an_empty_history_exports_just_the_header() {
    assert_eq!(
        Notebook::default().export_csv(),
        "expression,result,approximate,angle\r\n"
    );
    let csv = book().export_csv();
    assert!(csv.ends_with("\r\n"));
    // Records end CRLF; no bare line feed is left inside a field.
    assert!(
        !csv.replace("\r\n", "").contains('\n'),
        "unexpected bare line feed: {csv:?}"
    );
}
