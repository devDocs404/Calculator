//! Plain-text pages. Only the source and selected page are saved, never derived answers.
use crate::{
    engine::{self, Value},
    model::{self, Notebook},
    units,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

mod rates;
pub use rates::Rates;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pages {
    pub texts: Vec<String>,
    pub active: usize,
    pub cached_rates: Option<String>,
}

impl Pages {
    pub fn current(&mut self) -> &mut String {
        if self.texts.is_empty() {
            self.texts.push(String::new());
        }
        self.active = self.active.min(self.texts.len() - 1);
        &mut self.texts[self.active]
    }

    pub fn add(&mut self) {
        self.active = self.texts.len();
        self.texts.push(String::new());
    }
}

#[derive(Debug, PartialEq)]
pub enum Line {
    Note,
    Result(String),
    Error(String),
}

/// Evaluation is local to one pass, so editing an earlier line cannot leave stale names.
pub fn evaluate(text: &str, book: &Notebook, rates: &Rates) -> Vec<Line> {
    let mut vars = book.engine_variables();
    let mut context = book.context();
    text.split('\n')
        .map(|raw| {
            let source = raw
                .split('#')
                .next()
                .unwrap_or_default()
                .split("//")
                .next()
                .unwrap_or_default()
                .trim();
            if source.is_empty() {
                return Line::Note;
            }
            let assignment = model::assignment(source);
            let expr = assignment.map_or(source, |(_, rhs)| rhs.trim());
            let conversion = conversion(expr);
            let input = conversion.map_or(expr, |(amount, _, _)| amount);
            let calculate = || -> Result<_, String> {
                if let Some((name, _)) = assignment {
                    model::check_variable_name(name)?;
                }
                let value = engine::evaluate_with(&model::complete_brackets(input), context, &vars)
                    .map_err(|error| error.message)?;
                if let Some((_, from, to)) = conversion {
                    convert(value, from, to, rates)
                } else {
                    Ok((value, String::new(), false))
                }
            };
            let (value, suffix, money) = match calculate() {
                Ok(result) => result,
                Err(message) => {
                    if let Some((name, _)) = assignment {
                        vars.remove(&name.to_lowercase());
                    } else if !looks_like_math(input) {
                        return Line::Note;
                    }
                    return Line::Error(book.language.text(message));
                }
            };
            if let Some((name, _)) = assignment {
                vars.insert(name.to_lowercase(), value);
            }
            context.ans = value.number;
            context.ans_approximate = value.approximate;
            let mut style = book.numbers;
            if money && style.decimals.is_none() && value.number.abs() >= Decimal::new(1, 2) {
                style.decimals = Some(2);
            }
            let number = style.show(&value.text(), book.language);
            let marker = if value.approximate { "≈ " } else { "" };
            Line::Result(format!("{marker}{number}{suffix}"))
        })
        .collect()
}

// Invalid prose is not a calculator error. Explicit comments always win, even for math.
fn looks_like_math(expr: &str) -> bool {
    expr.contains(['+', '*', '/', '^', '%', '=', '×', '÷', '<', '>'])
        || expr.contains('(') && !expr.contains(" (")
        || expr.starts_with(|c: char| c.is_ascii_digit() || c == '-') && expr.contains('-')
        || expr
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | ' '))
}

fn conversion(expr: &str) -> Option<(&str, &str, &str)> {
    let lower = expr.to_ascii_lowercase();
    let (left, right) = lower.rsplit_once(" to ")?;
    let left = left.trim_end();
    let to = right.trim();
    let from = ["imp gal", "fl oz"]
        .into_iter()
        .find(|unit| left.ends_with(unit))
        .or_else(|| left.split_whitespace().next_back())?;
    let amount = expr.get(..left.strip_suffix(from)?.len())?.trim_end();
    let from = expr.get(amount.len()..left.len())?.trim();
    let to = expr.get(expr.len().checked_sub(to.len())?..)?;
    (!amount.is_empty() && !to.is_empty()).then_some((amount, from, to))
}

fn convert(
    mut value: Value,
    from: &str,
    to: &str,
    rates: &Rates,
) -> Result<(Value, String, bool), String> {
    for (category, group) in units::CATEGORIES.iter().enumerate() {
        let find = |name: &str| {
            group.units.iter().position(|u| {
                u.symbol
                    .trim_start_matches('°')
                    .eq_ignore_ascii_case(name.trim_start_matches('°'))
                    || u.name.eq_ignore_ascii_case(name)
            })
        };
        if let (Some(a), Some(b)) = (find(from), find(to)) {
            value.number = units::convert(value.number, category, a, b)?;
            return Ok((value, format!(" {}", group.units[b].symbol), false));
        }
    }
    let to = to.to_ascii_uppercase();
    let from = from.to_ascii_uppercase();
    value.number = rates.convert(value.number, &from, &to)?;
    value.approximate |= from != to;
    Ok((value, format!(" {to}"), true))
}
