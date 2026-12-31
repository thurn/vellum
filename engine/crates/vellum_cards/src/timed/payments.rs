//! Payment retries. A test names no mana to pay with, so a run that disagrees may only have paid
//! otherwise than `XMage`'s player did.

use vellum_engine::CardTable;

use super::{Outcome, Record, Report, run};

/// The most runs of one test, the first included.
const MOST_RUNS: usize = 8;

/// Plays `record` taking the first payment plan. When that disagrees, plays it again with each
/// other plan of the first payment that had several, and returns the first run that agrees,
/// marked `payment_dependent`; otherwise the first run.
pub(super) fn play(cards: &'static CardTable, record: &Record) -> Report {
    let first = run(cards, record, 0);
    if first.outcome != Outcome::Disagrees {
        return first;
    }
    (1..first.plans.min(MOST_RUNS))
        .map(|plan| run(cards, record, plan))
        .find(|report| report.outcome == Outcome::Agrees)
        .map_or(first, |mut report| {
            report.payment_dependent = true;
            report
        })
}
