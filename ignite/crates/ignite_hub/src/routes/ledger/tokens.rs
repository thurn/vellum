//! The dollars of cloud sessions, which the ledger adds to the dollars that machines posted.
//!
//! A machine posts a ticket's cost already priced, as `ticket_spend` windows. A cloud session
//! reports only the tokens of each model request (`cloud_usage`), so the ledger prices each one
//! from the file `[hub] token_prices` names. The efficiency dashboard prices its transcripts
//! from the same file, by the same rules: the latest table dated on or before the request's day,
//! else the earliest; a model id with a suffix takes its base id's price; a request whose
//! context is over `above.tokens` takes the `above` price. Cache writes are priced at the
//! 5-minute rate (`cache_write`), because a session does not report how long it kept them.
//!
//! A machine can also post windows for a cloud session, from the transcript the session
//! uploaded. Those already count its requests, so its `cloud_usage` rows are left out, except
//! its subagents' requests ([`SUBAGENT_REQUEST_PREFIX`]): the upload does not hold them.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use rusqlite::{Connection, params};
use serde::Deserialize;

use ignite_core::protocol::cloud::SUBAGENT_REQUEST_PREFIX;

use super::{Period, Spend};

/// The token use of every cloud request made in the period.
pub(super) const USAGE_SQL: &str = "SELECT session, ticket, model, at, input_tokens, \
        output_tokens, cache_creation_input_tokens, cache_read_input_tokens, request \
    FROM cloud_usage WHERE julianday(at) >= julianday(?1, ?2) ORDER BY at, session, request";

/// The windows that reach into the period, whenever they started: a session with any of them
/// is already counted.
pub(super) const WINDOWS_SQL: &str = "SELECT window, json_extract(data, '$.session') \
    FROM ticket_spend WHERE julianday(end) >= julianday(?1, ?2)";

/// Dollars per million tokens. The file's other keys, such as `cache_write_1h`, are not read.
#[derive(Debug, Deserialize)]
struct Price {
    input: f64,
    cache_write: f64,
    cache_read: f64,
    output: f64,
    above: Option<Box<Above>>,
}

#[derive(Debug, Deserialize)]
struct Above {
    tokens: u64,
    #[serde(flatten)]
    price: Price,
}

#[derive(Debug, Deserialize)]
struct Table {
    as_of: String,
    models: BTreeMap<String, Price>,
}

#[derive(Debug, Deserialize)]
struct Prices {
    tables: Vec<Table>,
}

impl Prices {
    fn load(path: Option<&Path>) -> Result<Prices, String> {
        let path = path.ok_or("the hub has no price file ([hub] token_prices)")?;
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let mut prices: Prices = serde_json::from_str(&text)
            .map_err(|e| format!("cannot parse {}: {e}", path.display()))?;
        prices.tables.sort_by(|a, b| a.as_of.cmp(&b.as_of));
        Ok(prices)
    }

    /// The price of `model` on `day` (`YYYY-MM-DD`).
    fn find(&self, model: &str, day: &str) -> Option<&Price> {
        let later = self.tables.partition_point(|t| t.as_of.as_str() <= day);
        let models = &self.tables.get(later.saturating_sub(1))?.models;
        models.get(model).or_else(|| {
            models
                .iter()
                .filter(|(name, _)| {
                    model
                        .strip_prefix(name.as_str())
                        .is_some_and(|rest| rest.starts_with(['-', '[']))
                })
                .max_by_key(|(name, _)| name.len())
                .map(|(_, price)| price)
        })
    }
}

/// One request's tokens.
struct Tokens {
    input: u64,
    output: u64,
    cache_write: u64,
    cache_read: u64,
}

impl Tokens {
    fn dollars(&self, price: &Price) -> f64 {
        let context = self.input + self.cache_write + self.cache_read;
        let price = match &price.above {
            Some(above) if context > above.tokens => &above.price,
            _ => price,
        };
        (self.input as f64 * price.input
            + self.output as f64 * price.output
            + self.cache_write as f64 * price.cache_write
            + self.cache_read as f64 * price.cache_read)
            / 1_000_000.0
    }
}

/// Adds the priced requests of cloud sessions to `spend`, and notes there what could not be
/// priced.
pub(super) fn add_cloud(
    conn: &Connection,
    period: &Period,
    prices: Option<&Path>,
    spend: &mut Spend,
) -> rusqlite::Result<()> {
    let bounds = params![period.now, period.since];
    let mut posted = HashSet::new();
    let mut windows = conn.prepare(WINDOWS_SQL)?;
    let mut rows = windows.query(bounds)?;
    while let Some(row) = rows.next()? {
        // A window's key is `<provider>:<transcript>:<start>`, and a cloud session's
        // transcript is named after the session.
        let key: String = row.get(0)?;
        posted.extend(key.split(':').nth(1).map(str::to_owned));
        posted.extend(row.get::<_, Option<String>>(1)?);
    }
    let prices = Prices::load(prices);
    let mut unpriced: BTreeMap<String, u64> = BTreeMap::new();
    let mut usage = conn.prepare(USAGE_SQL)?;
    let mut rows = usage.query(bounds)?;
    while let Some(row) = rows.next()? {
        let subagent = row
            .get::<_, String>(8)?
            .starts_with(SUBAGENT_REQUEST_PREFIX);
        if !subagent && posted.contains(&row.get::<_, String>(0)?) {
            continue;
        }
        let count = |column| {
            row.get::<_, i64>(column)
                .map(|n| u64::try_from(n).unwrap_or(0))
        };
        let tokens = Tokens {
            input: count(4)?,
            output: count(5)?,
            cache_write: count(6)?,
            cache_read: count(7)?,
        };
        // Claude Code records some replies of its own as requests with no tokens.
        if tokens.input + tokens.output + tokens.cache_write + tokens.cache_read == 0 {
            continue;
        }
        let (ticket, model, at): (String, String, String) = (row.get(1)?, row.get(2)?, row.get(3)?);
        let Ok(prices) = &prices else {
            *unpriced.entry(model).or_default() += 1;
            continue;
        };
        match prices.find(&model, at.get(..10).unwrap_or(&at)) {
            Some(price) => spend.add(ticket, tokens.dollars(price), 0.0),
            None => *unpriced.entry(model).or_default() += 1,
        }
    }
    if let (Err(error), false) = (&prices, unpriced.is_empty()) {
        spend
            .notes
            .push(format!("cloud sessions cannot be priced: {error}"));
    }
    spend.notes.extend(unpriced.into_iter().map(|(model, n)| {
        format!("no price for model {model}: {n} cloud requests are left out of the dollars")
    }));
    Ok(())
}
