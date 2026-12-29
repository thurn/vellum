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
//!
//! A test's input hash covers the files its last run opened (see `crate::checks::run_reads`), so
//! a run that opens other files stores its result under a new hash. The round used to throw such
//! a verdict away, because its hash was not the obligation's. Release train 31 (December 23)
//! lost 1,102 verdicts of its first round this way. The next round listed the new hashes and
//! found 1,101 stored passes, but the one stored failure had to run again, the hub had no CPU
//! allowance left for it, and the generation waited 70 minutes with nothing else to run. Now the
//! round lists the families of such checks again at the same head. When the head lists a check
//! under a new key, the obligation takes that key, and a verdict for it counts, from this
//! round's run or another machine's. A verdict for a key the head does not list, such as from a
//! tree whose files were changed, is still no verdict.

use std::collections::{BTreeSet, HashMap, HashSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::Evidence;
use ignite_core::traits::Result;

use super::super::round::require_running;
use super::super::run_plan::cached_verdict;
use super::super::verify::count;
use super::super::{FamilyFilter, ListingPhase, Narrowed, TipCheck, TipRun, TipVerifier, meter};
use crate::server::Context;

/// The obligations the head now lists under another input hash: each key the round listed first,
/// with its new key.
pub(super) type Rekeyed = HashMap<ResultKey, ResultKey>;

/// Adds each run in `runs` of a check in `admitted` to `verdicts`, under the key the round listed
/// first. A run is a verdict only for the key the head lists the check under: its new key in
/// `rekeyed`, or else the listed one. Returns the finished runs that name other inputs.
fn accept<'a>(
    runs: Vec<TipRun>,
    admitted: impl IntoIterator<Item = &'a TipCheck>,
    rekeyed: &Rekeyed,
    verdicts: &mut HashMap<ResultKey, TipRun>,
) -> Vec<TipRun> {
    let admitted: HashMap<&CheckName, &ResultKey> = admitted
        .into_iter()
        .map(|check| (&check.check, &check.key))
        .collect();
    let mut strays = Vec::new();
    for run in runs {
        let Some(&listed) = admitted.get(&run.check) else {
            continue;
        };
        let key = rekeyed.get(listed).unwrap_or(listed);
        if (run.outcome == Outcome::Incomplete || run.input_hash.as_ref() == Some(&key.hash))
            && run.failure_key.as_ref().is_none_or(|failed| failed == key)
        {
            verdicts.insert(listed.clone(), run);
        } else {
            strays.push(run);
        }
    }
    strays
}

impl TipVerifier {
    /// Gives a verdict to each check of `admitted`, the obligations this round chose to run, from
    /// `runs`, what its batches ran. A check they left without one takes a stored pass, and every
    /// other check is run again once (see the module comment). Checks the round's CPU allowance
    /// left for later slices are not in `admitted`, so they stay for those slices. Returns how
    /// many checks ran again, and the answered checks whose key changed.
    pub(super) fn settle_train<'a>(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        admitted: impl IntoIterator<Item = &'a TipCheck>,
        runs: Vec<TipRun>,
        verdicts: &mut HashMap<ResultKey, TipRun>,
        tally: &mut meter::Tally,
    ) -> Result<(usize, Rekeyed)> {
        // This machine wrote these files, so a report may quote them. Without this, every report
        // of a train round gave only the path of a log that no other machine can read.
        self.own_outputs
            .extend(runs.iter().filter_map(|run| run.output.clone()));
        let admitted: Vec<&TipCheck> = admitted.into_iter().collect();
        let mut rekeyed = Rekeyed::new();
        let strays = accept(runs, admitted.iter().copied(), &rekeyed, verdicts);
        let mut seen = HashSet::new();
        let left: Vec<&TipCheck> = admitted
            .into_iter()
            .filter(|check| !verdicts.contains_key(&check.key) && seen.insert(&check.key))
            .collect();
        if left.is_empty() {
            return Ok((0, rekeyed));
        }
        // A check whose run named other inputs is not looked up under its listed key, where an
        // older pass could hide the failure this round has just seen.
        let strayed: HashSet<CheckName> = strays.iter().map(|run| run.check.clone()).collect();
        let (strayed, asked): (Vec<_>, Vec<_>) = left
            .into_iter()
            .partition(|check| strayed.contains(&check.check));
        let mut stored = 0;
        let (mut rerun, mut unknown) = take_stored(ctx, asked, &rekeyed, verdicts, &mut stored);
        unknown.extend(strayed);
        self.relist_moved(ctx, tip, &unknown, &mut rekeyed);
        accept(strays, unknown.iter().copied(), &rekeyed, verdicts);
        unknown.retain(|check| !verdicts.contains_key(&check.key));
        let (moved, unmoved): (Vec<_>, Vec<_>) = unknown
            .into_iter()
            .partition(|check| rekeyed.contains_key(&check.key));
        let (failed, unrun) = take_stored(ctx, moved, &rekeyed, verdicts, &mut stored);
        rerun.extend(failed.into_iter().chain(unrun).chain(unmoved));
        tally.cached = tally.cached.saturating_add(count(stored));
        eprintln!(
            "ignite: train round at {tip}: {stored} passes stored by other machines, {} checks \
             listed again under new input hashes, and {} checks to run again because another \
             machine failed them or none ran them",
            rekeyed.len(),
            rerun.len()
        );
        let mut ran = 0;
        if !rerun.is_empty() {
            require_running()?;
            self.require_machine_on()?;
            let names: Vec<CheckName> = rerun.iter().map(|check| check.check.clone()).collect();
            let runs = self.work.run(ctx, tip, &names, true, true);
            ran = runs.len();
            self.own_outputs
                .extend(runs.iter().filter_map(|run| run.output.clone()));
            let strays = accept(runs, rerun.iter().copied(), &rekeyed, verdicts);
            // The first run of a check whose helper left it can change its hash too.
            if !strays.is_empty() {
                rerun.retain(|check| strays.iter().any(|run| run.check == check.check));
                self.relist_moved(ctx, tip, &rerun, &mut rekeyed);
                accept(strays, rerun, &rekeyed, verdicts);
            }
        }
        rekeyed.retain(|listed, _| verdicts.contains_key(listed));
        Ok((ran, rekeyed))
    }

    /// Lists the families of `checks` again at `tip`, and records in `rekeyed` each check the
    /// head now lists under another input hash. A listing that fails changes no key, so its
    /// checks are run again or wait for the next round. A build's hash does not depend on its
    /// runs, so builds are not listed again.
    fn relist_moved(
        &self,
        ctx: &Context,
        tip: &Commit,
        checks: &[&TipCheck],
        rekeyed: &mut Rekeyed,
    ) {
        let checks: Vec<&&TipCheck> = checks.iter().filter(|check| !check.is_build()).collect();
        let families: BTreeSet<String> = checks.iter().map(|check| check.family.clone()).collect();
        if families.is_empty() {
            return;
        }
        let base = self.train.as_ref().expect("claimed train").base();
        let listing = self.edited_in_train(ctx, base, tip).and_then(|edited| {
            let narrowed = Narrowed {
                edited: &edited,
                required: true,
            };
            let filter = FamilyFilter::Required(&families, Some(narrowed));
            self.candidate_checks_for(ctx, tip, ListingPhase::Other, filter, true)
        });
        let listing = match listing {
            Ok(listing) => listing,
            Err(error) => {
                eprintln!("ignite: the train round could not list its checks again: {error}");
                return;
            }
        };
        let now: HashMap<_, _> = listing
            .checks
            .iter()
            .map(|check| ((&check.key.check, check.key.platform), &check.key))
            .collect();
        for check in checks {
            match now.get(&(&check.key.check, check.key.platform)) {
                Some(&key) if *key != check.key => {
                    rekeyed.insert(check.key.clone(), key.clone());
                }
                _ => {
                    rekeyed.remove(&check.key);
                }
            }
        }
    }

    /// Gives each obligation of `rekeyed` its new key, in `checks`, in the evidence's obligations
    /// and in `verdicts`. The round then reports its evidence as a relisting, since it replaces
    /// obligations the hub may already hold.
    pub(super) fn rekey_train(
        &mut self,
        rekeyed: &Rekeyed,
        checks: &mut [TipCheck],
        evidence: &mut Evidence,
        verdicts: &mut HashMap<ResultKey, TipRun>,
    ) {
        if rekeyed.is_empty() {
            return;
        }
        let keys = checks.iter_mut().map(|check| &mut check.key);
        for key in keys.chain(&mut evidence.required) {
            if let Some(new) = rekeyed.get(key) {
                key.clone_from(new);
            }
        }
        for (listed, new) in rekeyed {
            if let Some(run) = verdicts.remove(listed) {
                verdicts.insert(new.clone(), run);
            }
        }
        self.train.as_mut().expect("claimed train").relisted = true;
    }
}

/// Takes the stored pass of each check in `checks` as its verdict, under the key the head lists
/// it by (see [`Rekeyed`]), and counts it in `stored`. Returns the other checks: those with a
/// stored result that does not answer them, and those with none.
fn take_stored<'a>(
    ctx: &Context,
    checks: Vec<&'a TipCheck>,
    rekeyed: &Rekeyed,
    verdicts: &mut HashMap<ResultKey, TipRun>,
    stored: &mut usize,
) -> (Vec<&'a TipCheck>, Vec<&'a TipCheck>) {
    let (mut unanswered, mut unknown) = (Vec::new(), Vec::new());
    if checks.is_empty() {
        return (unanswered, unknown);
    }
    let keys: Vec<ResultKey> = checks
        .iter()
        .map(|check| rekeyed.get(&check.key).unwrap_or(&check.key).clone())
        .collect();
    // A failed lookup leaves every check to run here, which still gives it a verdict.
    let hits = ctx.hub.lookup(&keys).unwrap_or_else(|error| {
        eprintln!("ignite: the train round could not look up other machines' results: {error}");
        Vec::new()
    });
    for ((check, key), hit) in checks
        .into_iter()
        .zip(&keys)
        .zip(hits.into_iter().chain(std::iter::repeat(None)))
    {
        match hit.filter(|hit| hit.key == *key) {
            Some(hit) if check.reuse && hit.outcome == Outcome::Pass => {
                verdicts.insert(check.key.clone(), cached_verdict(check, hit));
                *stored += 1;
            }
            Some(_) => unanswered.push(check),
            None => unknown.push(check),
        }
    }
    (unanswered, unknown)
}
