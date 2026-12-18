//! A train round gives a verdict to every obligation it can before it reports, so a generation
//! needs one round on each platform.
//!
//! Release train 8 (cut at 6:44 PM on December 17) took 108 minutes to give every obligation of
//! its first generation a verdict. Its first round on macOS ran for 76 minutes, and three more
//! rounds then took 32 minutes to run 127, 18 and 0 checks. Helpers (`[train] helpers`) had run
//! some of the round's portable batches, and the round that owned them found their results only
//! by the lookup of its next round. A helper's failure was then run again in that next round
//! before it could hold the train, and each round listed every family and looked up all 35,949
//! obligations again for those few checks.
//!
//! Now, after its batches, the round looks up the obligations it still has no verdict for. A
//! stored pass is its verdict. A stored failure, a result the hub no longer trusts, and a check
//! that no machine ran (a helper still holds its batch, or went offline holding it) run again
//! here, once. A later round is needed only when such a run itself ends without a verdict.

use std::collections::{HashMap, HashSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::traits::Result;

use super::super::round::require_running;
use super::super::run_plan::cached_verdict;
use super::super::verify::count;
use super::super::{TipCheck, TipRun, TipVerifier, meter};
use crate::server::Context;

/// Adds each run in `runs` of a check in `admitted` to `verdicts`, under the check's key. A run
/// whose input hash or failure key names other inputs is not a verdict for that key.
pub(super) fn accept<'a>(
    runs: Vec<TipRun>,
    admitted: impl IntoIterator<Item = &'a TipCheck>,
    verdicts: &mut HashMap<ResultKey, TipRun>,
) {
    let admitted: HashMap<&CheckName, &ResultKey> = admitted
        .into_iter()
        .map(|check| (&check.check, &check.key))
        .collect();
    for run in runs {
        if let Some(&key) = admitted.get(&run.check)
            && (run.outcome == Outcome::Incomplete || run.input_hash.as_ref() == Some(&key.hash))
            && run.failure_key.as_ref().is_none_or(|failed| failed == key)
        {
            verdicts.insert(key.clone(), run);
        }
    }
}

impl TipVerifier {
    /// Gives a verdict to each check of `admitted`, the obligations this round chose to run,
    /// that its batches left without one: a stored pass is taken, and every other check is run
    /// again once (see the module comment). Checks the round's CPU allowance left for later
    /// slices are not in `admitted`, so they stay for those slices. Returns how many checks ran.
    pub(super) fn settle_train<'a>(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        admitted: impl IntoIterator<Item = &'a TipCheck>,
        verdicts: &mut HashMap<ResultKey, TipRun>,
        tally: &mut meter::Tally,
    ) -> Result<usize> {
        let mut seen = HashSet::new();
        let left: Vec<&TipCheck> = admitted
            .into_iter()
            .filter(|check| !verdicts.contains_key(&check.key) && seen.insert(&check.key))
            .collect();
        if left.is_empty() {
            return Ok(0);
        }
        let keys: Vec<ResultKey> = left.iter().map(|check| check.key.clone()).collect();
        // A failed lookup leaves every check to run here, which still gives it a verdict.
        let hits = ctx.hub.lookup(&keys).unwrap_or_else(|error| {
            eprintln!("ignite: the train round could not look up other machines' results: {error}");
            Vec::new()
        });
        let mut stored = 0;
        let mut rerun = Vec::new();
        for (check, hit) in left
            .into_iter()
            .zip(hits.into_iter().chain(std::iter::repeat(None)))
        {
            match hit.filter(|hit| hit.key == check.key && check.reuse) {
                Some(hit) if hit.outcome == Outcome::Pass => {
                    verdicts.insert(check.key.clone(), cached_verdict(check, hit));
                    stored += 1;
                }
                _ => rerun.push(check),
            }
        }
        tally.cached = tally.cached.saturating_add(count(stored));
        eprintln!(
            "ignite: train round at {tip}: {stored} passes stored by other machines, and {} \
             checks to run again because another machine failed them or none ran them",
            rerun.len()
        );
        if rerun.is_empty() {
            return Ok(0);
        }
        require_running()?;
        self.require_machine_on()?;
        let names: Vec<CheckName> = rerun.iter().map(|check| check.check.clone()).collect();
        let runs = self.work.run(ctx, tip, &names, true, true);
        let ran = runs.len();
        accept(runs, rerun, verdicts);
        Ok(ran)
    }
}
