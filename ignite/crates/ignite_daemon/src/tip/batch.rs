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
        self.bisect_landings(ctx, good, tip, checks, &landings)
    }

    pub(super) fn bisect_landings(
        &self,
        ctx: &Context,
        good: &Commit,
        tip: &Commit,
        checks: &[&TipCheck],
        landings: &[TipLanding],
    ) -> Result<Found> {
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
            landings,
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
                    search.confirm_range(low, high, depth, None, &names, &mut found)?;
                    continue;
                }
                if depth == MAX_RUNS {
                    let why = format!("it reached its limit of {MAX_RUNS} runs");
                    search.confirm_range(low, high, depth, Some(why), &names, &mut found)?;
                    continue;
                }
                let mid = usize::midpoint(low, high);
                let Some(at) = landings[search.candidates[mid - 1]].last() else {
                    continue;
                };
                let Some(outcomes) = search.probe(at, &names, false)? else {
                    return Ok(found);
                };
                let mut stopped = Vec::new();
                for name in names {
                    match outcomes.get(&name) {
                        Some(Outcome::Fail) => next.entry((low, mid)).or_default().push(name),
                        Some(Outcome::Pass | Outcome::Flaky) => {
                            next.entry((mid, high)).or_default().push(name);
                        }
                        _ => stopped.push(name),
                    }
                }
                if !stopped.is_empty() {
                    let why = format!("the run at {at} was incomplete");
                    search.confirm_range(low, high, depth + 1, Some(why), &stopped, &mut found)?;
                }
            }
            pending = next;
        }
        Ok(found)
    }
}

impl Search<'_> {
    /// None means the train has no time for another probe. An incomplete
    /// check still has an outcome and can narrow the range for other checks.
    fn probe(&self, at: &Commit, names: &[CheckName], fresh: bool) -> Result<Option<Outcomes>> {
        self.verifier.require_search(self.ctx)?;
        if self.verifier.train_search_expired(self.ctx) {
            return Ok(None);
        }
        self.verifier.require_machine_on()?;
        Ok(Some(
            self.verifier
                .probe(self.ctx, at, names, fresh)
                .into_iter()
                .map(|run| {
                    let outcome = super::culprit::probe_outcome(&run);
                    (run.check, outcome)
                })
                .collect(),
        ))
    }

    fn confirm_range(
        &self,
        low: usize,
        high: usize,
        depth: u32,
        stopped: Option<String>,
        names: &[CheckName],
        found: &mut Found,
    ) -> Result<()> {
        let first = self.candidates[low];
        let last = self.candidates[high - 1];
        let Some(bad) = self.landings[last].last() else {
            return Ok(());
        };
        let Some(before) = first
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
            let Some(results) = self.probe(bad, names, false)? else {
                return Ok(());
            };
            Some(results)
        };
        let Some(prior) = self.probe(before, names, true)? else {
            return Ok(());
        };
        let Some(fresh) = self.probe(bad, names, true)? else {
            return Ok(());
        };
        let runs = depth + 2 + u32::from(original.is_some());
        let suspects = self.landings[first..=last].to_vec();
        let search = match stopped {
            None => CulpritSearch::Bisected { runs },
            Some(why) => CulpritSearch::EndedEarly {
                runs,
                candidates: u32::try_from(suspects.len()).unwrap_or(u32::MAX),
                why,
            },
        };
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
                    suspects: suspects.clone(),
                    first_bad: bad.clone(),
                    last_good: before.clone(),
                    runs,
                    search: search.clone(),
                    unconfirmed: None,
                },
            );
        }
        Ok(())
    }
}
