//! A tally of the time Ignite spends in its own calls (hub requests and `git` commands), so a
//! tip round that spends much of its time between commands can say where.
//!
//! A tip round's record counts the time its check commands, listings and builds took. What is
//! left over is the round's "other" time (see "How long a round takes" in `docs/ignite.md`),
//! which says that time went somewhere but not where. Each hub request and each `git` command
//! adds its wall time here under a label, the round clears the tally when it starts, and its
//! log line names the labels that took longest. The tally is process-wide, so a landing running
//! in the same daemon adds its calls to it too: read the figures as an upper bound for the round.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

/// Calls and seconds for one label.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Calls {
    pub count: u32,
    pub seconds: f64,
}

static TALLY: Mutex<BTreeMap<String, Calls>> = Mutex::new(BTreeMap::new());

/// Adds one call of `seconds` under `label`.
pub fn record(label: &str, seconds: f64) {
    let mut tally = TALLY.lock().unwrap_or_else(PoisonError::into_inner);
    let calls = tally.entry(label.to_owned()).or_default();
    calls.count = calls.count.saturating_add(1);
    calls.seconds += seconds.max(0.0);
}

/// Empties the tally.
pub fn clear() {
    TALLY.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

/// The `limit` labels that took the longest since the last [`clear`], longest first.
pub fn longest(limit: usize) -> Vec<(String, Calls)> {
    let tally = TALLY.lock().unwrap_or_else(PoisonError::into_inner);
    let mut all: Vec<_> = tally.iter().map(|(k, v)| (k.clone(), *v)).collect();
    all.sort_by(|a, b| b.1.seconds.total_cmp(&a.1.seconds));
    all.truncate(limit);
    all
}

/// The labels from [`longest`] in one line, such as `POST /tips/costs 3 calls 12.4 s`.
pub fn summary(limit: usize) -> String {
    longest(limit)
        .iter()
        .map(|(label, calls)| format!("{label} {} calls {:.1} s", calls.count, calls.seconds))
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_labels_come_first() {
        clear();
        record("git fetch", 1.0);
        record("POST /tips/costs", 2.0);
        record("git fetch", 3.0);
        let top = longest(1);
        assert_eq!(top[0].0, "git fetch");
        assert_eq!(top[0].1.count, 2);
        assert!((top[0].1.seconds - 4.0).abs() < 1e-9);
        clear();
        assert!(longest(5).is_empty());
    }
}
