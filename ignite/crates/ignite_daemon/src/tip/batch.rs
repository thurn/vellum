//! A candidate search probes all unresolved failures in a range together, including
//! failures from different families. Only checks that diverge at a midpoint need
//! different subranges. A bad boundary must reproduce without the result cache.

use std::collections::HashMap;

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::tipround::CulpritSearch;
use ignite_core::traits::Result;

use super::{Culprit, MAX_RUNS, TipCheck, TipLanding, TipVerifier, touches};
use crate::server::Context;

type Outcomes = HashMap<CheckName, Outcome>;
type Found = HashMap<CheckName, Culprit>;

/// Which of the searches a round runs at once a search is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lane {
    /// The round's only search, or the first of two. Its probes may take the machine's last free
    /// landing tree.
    First,
    /// The search that runs beside the first one. Its probes leave a landing tree free.
    Beside,
}

/// Who follows a search while it runs.
pub(super) struct Watch<'a> {
    pub lane: Lane,
    /// Called with the culprits of a range as soon as it is confirmed.
    pub found: &'a mut dyn FnMut(Vec<(CheckName, Culprit)>) -> Result<()>,
    /// Asked before each probe. The search ends once it says so.
    pub stop: &'a dyn Fn() -> bool,
}

struct Search<'a> {
    verifier: &'a TipVerifier,
    ctx: &'a Context,
    good: &'a Commit,
    tip: &'a Commit,
    landings: &'a [TipLanding],
    candidates: Vec<usize>,
    lane: Lane,
    stop: &'a dyn Fn() -> bool,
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
        let mut all = Found::new();
        let watch = Watch {
            lane: Lane::First,
            found: &mut |found| {
                all.extend(found);
                Ok(())
            },
            stop: &|| false,
        };
        self.watch_bisection(ctx, good, tip, checks, landings, watch)?;
        Ok(all)
    }

    /// Bisects `checks` together and follows the range with the most failures to its culprit
    /// before it starts another, so that the first culprit is confirmed as early as it can be.
    pub(super) fn watch_bisection(
        &self,
        ctx: &Context,
        good: &Commit,
        tip: &Commit,
        checks: &[&TipCheck],
        landings: &[TipLanding],
        watch: Watch<'_>,
    ) -> Result<()> {
        if landings.last().and_then(TipLanding::last) != Some(tip) {
            return Ok(());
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
        let Watch { lane, found, stop } = watch;
        let search = Search {
            verifier: self,
            ctx,
            good,
            tip,
            landings,
            candidates,
            lane,
            stop,
        };
        let names: Vec<_> = checks.iter().map(|check| check.check.clone()).collect();
        let mut pending = vec![(0, search.candidates.len(), 0, names)];
        while let Some((low, high, depth, names)) = pending.pop() {
            if high - low == 1 {
                search.confirm_range(low, high, depth, None, &names, found)?;
                continue;
            }
            if depth == MAX_RUNS {
                let why = format!("it reached its limit of {MAX_RUNS} runs");
                search.confirm_range(low, high, depth, Some(why), &names, found)?;
                continue;
            }
            let mid = usize::midpoint(low, high);
            let Some(at) = landings[search.candidates[mid - 1]].last() else {
                continue;
            };
            let Some(outcomes) = search.probe(at, &names, false)? else {
                return Ok(());
            };
            let (mut older, mut newer, mut stopped) = (Vec::new(), Vec::new(), Vec::new());
            for name in names {
                match outcomes.get(&name) {
                    Some(Outcome::Fail) => older.push(name),
                    Some(Outcome::Pass | Outcome::Flaky) => newer.push(name),
                    _ => stopped.push(name),
                }
            }
            if !stopped.is_empty() {
                let why = format!("the run at {at} was incomplete");
                search.confirm_range(low, high, depth + 1, Some(why), &stopped, found)?;
            }
            // The last one pushed is searched next: the half with the most failures, or the older
            // half when both have as many.
            let mut halves = [(mid, high, newer), (low, mid, older)];
            halves.sort_by_key(|(_, _, names)| names.len());
            for (low, high, names) in halves {
                if !names.is_empty() {
                    pending.push((low, high, depth + 1, names));
                }
            }
        }
        Ok(())
    }
}

impl Search<'_> {
    /// None means the train has no time for another probe. An incomplete
    /// check still has an outcome and can narrow the range for other checks.
    fn probe(&self, at: &Commit, names: &[CheckName], fresh: bool) -> Result<Option<Outcomes>> {
        self.verifier.require_search(self.ctx)?;
        if (self.stop)() || self.verifier.train_search_expired(self.ctx) {
            return Ok(None);
        }
        self.verifier.require_machine_on()?;
        let mut outcomes = if fresh {
            Outcomes::new()
        } else {
            self.verifier.stored_verdicts(self.ctx, at, names)
        };
        let rest: Vec<_> = names
            .iter()
            .filter(|name| !outcomes.contains_key(name))
            .cloned()
            .collect();
        if !rest.is_empty() {
            let runs = self
                .verifier
                .try_probe_in(self.ctx, self.lane, at, &rest, fresh)
                .unwrap_or_else(|error| super::work::not_run(rest.iter(), &error));
            outcomes.extend(runs.into_iter().map(|run| {
                let outcome = super::culprit::probe_outcome(&run);
                (run.check, outcome)
            }));
        }
        Ok(Some(outcomes))
    }

    fn confirm_range(
        &self,
        low: usize,
        high: usize,
        depth: u32,
        stopped: Option<String>,
        names: &[CheckName],
        report: &mut dyn FnMut(Vec<(CheckName, Culprit)>) -> Result<()>,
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
        let mut found = Vec::new();
        for name in names {
            if original
                .as_ref()
                .is_some_and(|results| results.get(name) != Some(&Outcome::Fail))
                || prior.get(name) != Some(&Outcome::Pass)
                || fresh.get(name) != Some(&Outcome::Fail)
            {
                continue;
            }
            found.push((
                name.clone(),
                Culprit {
                    suspects: suspects.clone(),
                    first_bad: bad.clone(),
                    last_good: before.clone(),
                    runs,
                    search: search.clone(),
                    unconfirmed: None,
                },
            ));
        }
        if found.is_empty() {
            return Ok(());
        }
        report(found)
    }
}
