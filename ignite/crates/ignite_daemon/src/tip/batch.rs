//! A candidate search probes all unresolved failures in a range together, including
//! failures from different families. Only checks that diverge at a midpoint need
//! different subranges. A bad boundary must reproduce without the result cache.

use std::collections::{BTreeMap, HashMap};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::tipround::CulpritSearch;
use ignite_core::traits::Result;

use super::{Culprit, MAX_RUNS, TipCheck, TipLanding, TipVerifier, touches};
use crate::server::Context;

type Outcomes = HashMap<CheckName, Outcome>;
type Found = HashMap<CheckName, Culprit>;

struct Search<'a> {
    verifier: &'a TipVerifier,
    ctx: &'a Context,
    good: &'a Commit,
    tip: &'a Commit,
    landings: &'a [TipLanding],
    candidates: Vec<usize>,
}

impl TipVerifier {
    pub(super) fn candidate_bisect(
        &self,
        ctx: &Context,
        good: &Commit,
        tip: &Commit,
        checks: &[&TipCheck],
    ) -> Result<Found> {
        let landings = self.work.landings(ctx, good, tip)?;
        if landings.last().and_then(TipLanding::last) != Some(tip) {
            return Ok(Found::new());
        }
        let mut candidates: Vec<_> = landings
            .iter()
            .enumerate()
            .filter(|(_, landing)| {
                checks
                    .iter()
                    .any(|check| touches(&landing.paths, &check.inputs))
            })
            .map(|(i, _)| i)
            .collect();
        if candidates.is_empty() {
            candidates.extend(0..landings.len());
        }
        let search = Search {
            verifier: self,
            ctx,
            good,
            tip,
            landings: &landings,
            candidates,
        };
        let mut pending = BTreeMap::new();
        pending.insert(
            (0, search.candidates.len()),
            checks
                .iter()
                .map(|check| check.check.clone())
                .collect::<Vec<_>>(),
        );
        let mut found = Found::new();
        for depth in 0..=MAX_RUNS {
            if pending.is_empty() {
                break;
            }
            let mut next = BTreeMap::<_, Vec<_>>::new();
            for ((low, high), names) in pending {
                if high - low == 1 {
                    search.confirm(low, depth, &names, &mut found)?;
                    continue;
                }
                if depth == MAX_RUNS {
                    continue;
                }
                let mid = usize::midpoint(low, high);
                let Some(at) = landings[search.candidates[mid - 1]].last() else {
                    continue;
                };
                let outcomes = search.probe(at, &names, false)?;
                for name in names {
                    let range = match outcomes.get(&name) {
                        Some(Outcome::Fail) => (low, mid),
                        Some(Outcome::Pass) => (mid, high),
                        _ => continue,
                    };
                    next.entry(range).or_default().push(name);
                }
            }
            pending = next;
        }
        Ok(found)
    }
}

impl Search<'_> {
    fn probe(&self, at: &Commit, names: &[CheckName], fresh: bool) -> Result<Outcomes> {
        super::round::require_running()?;
        self.verifier.require_machine_on()?;
        Ok(self
            .verifier
            .probe(self.ctx, at, names, fresh)
            .into_iter()
            .map(|run| (run.check, run.outcome))
            .collect())
    }

    fn confirm(
        &self,
        pos: usize,
        depth: u32,
        names: &[CheckName],
        found: &mut Found,
    ) -> Result<()> {
        let index = self.candidates[pos];
        let landing = &self.landings[index];
        let Some(bad) = landing.last() else {
            return Ok(());
        };
        let Some(before) = index
            .checked_sub(1)
            .map_or(Some(self.good), |i| self.landings[i].last())
        else {
            return Ok(());
        };
        // A sole touching landing may precede the failing tip. Establish a failure
        // there as well as a fresh rerun, even when no bisection was necessary.
        let original = if bad == self.tip {
            None
        } else {
            Some(self.probe(bad, names, false)?)
        };
        let prior = self.probe(before, names, true)?;
        let fresh = self.probe(bad, names, true)?;
        let runs = depth + 2 + u32::from(original.is_some());
        for name in names {
            if original
                .as_ref()
                .is_some_and(|results| results.get(name) != Some(&Outcome::Fail))
                || prior.get(name) != Some(&Outcome::Pass)
                || fresh.get(name) != Some(&Outcome::Fail)
            {
                continue;
            }
            found.insert(
                name.clone(),
                Culprit {
                    suspects: vec![landing.clone()],
                    first_bad: bad.clone(),
                    last_good: before.clone(),
                    runs,
                    search: CulpritSearch::Bisected { runs },
                    unconfirmed: None,
                },
            );
        }
        Ok(())
    }
}
