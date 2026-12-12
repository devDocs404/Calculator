use crate::dates;
use rust_decimal::Decimal;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Reference units per EUR, from https://api.frankfurter.dev/v1/latest.
#[derive(Deserialize)]
pub struct Rates {
    base: String,
    date: String,
    rates: BTreeMap<String, Decimal>,
}

impl Rates {
    pub fn load(cache: Option<&str>) -> Self {
        let bundled = Self::parse(include_str!("../../assets/frankfurter.json"))
            .expect("valid bundled reference rates");
        cache
            .and_then(Self::parse)
            .filter(|r| r.date >= bundled.date)
            .unwrap_or(bundled)
    }

    pub fn date(&self) -> &str {
        &self.date
    }

    pub fn parse(json: &str) -> Option<Self> {
        let mut data: Self = serde_json::from_str(json).ok()?;
        if data.base != "EUR"
            || dates::format(dates::parse(&data.date)?, false) != data.date
            || !data.rates.contains_key("USD")
            || !data.rates.contains_key("TRY")
            || data.rates.iter().any(|(code, rate)| {
                code.len() != 3
                    || !code.bytes().all(|b| b.is_ascii_uppercase())
                    || *rate <= Decimal::ZERO
            })
        {
            return None;
        }
        data.rates.insert(data.base.clone(), Decimal::ONE);
        Some(data)
    }

    pub(super) fn convert(&self, amount: Decimal, from: &str, to: &str) -> Result<Decimal, String> {
        let rate = |key: &str| {
            self.rates
                .get(key)
                .copied()
                .ok_or("Unknown currency or incompatible units")
        };
        let (source, target) = (rate(from)?, rate(to)?);
        if from == to {
            return Ok(amount);
        }
        amount
            .checked_mul(target)
            .and_then(|n| n.checked_div(source))
            .ok_or_else(|| "Conversion outside the supported number range".into())
    }
}
