//! The scripted [`TipWork`] the tip tests verify with.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use ignite_core::ids::TreeId;
use ignite_core::ids::{CheckName, Commit, MachineId, RecordId};
use ignite_core::protocol::hub::{IncompleteReason, NewResult};
use ignite_core::protocol::{Class, Outcome};
use ignite_core::time::Timestamp;
use ignite_core::traits::{BuildResult, CommandSpec, Result};
use ignite_git::changed::CommitPaths;

use super::{commit, ticket};
use crate::server::Context;
use crate::tip::{
    CachedTipSet, CopyGates, FamilyFilter, ListingPhase, TipCheck, TipLanding, TipRun, TipSet,
    TipWork, Unlisted, ticketed_landings, touches,
};

/// Checks, run outcomes and landings scripted by commit. A run stores its results at the hub
/// under the keys the commit's checks have there, as the real runner does.
/// One run: the machine, the commit, the checks named and whether the cache was ignored.
pub(super) type Run = (MachineId, Commit, Vec<CheckName>, bool);

#[derive(Default)]
pub(super) struct FakeWork {
    /// Ranges across two branches cannot be represented by one list of landings.
    pub(super) histories: Mutex<HashMap<(Commit, Commit), Vec<Commit>>>,
    pub(super) gated: Mutex<Vec<Commit>>,
    /// The checks that each gate of a repair's copy judged, by the inputs that
    /// [`FakeWork::checks`] gives them and the files that moved since the last gate that passed.
    pub(super) copy_judged: Mutex<Vec<Vec<CheckName>>>,
    pub(super) during_gate: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    pub(super) gate_fails: Mutex<bool>,
    pub(super) checks: Mutex<HashMap<Commit, Vec<TipCheck>>>,
    pub(super) outcomes: Mutex<HashMap<(Commit, CheckName), Outcome>>,
    /// Outcomes a run that may reuse the cache returns in place of `outcomes`, as when a result
    /// stored for the same input hash at another commit answers it.
    pub(super) cached_outcomes: Mutex<HashMap<(Commit, CheckName), Outcome>>,
    pub(super) landings: Mutex<Vec<TipLanding>>,
    pub(super) exact_landing_ranges: Mutex<bool>,
    /// Commits with no kept check listing, even though a fresh listing is available.
    pub(super) cold_listings: Mutex<HashSet<Commit>>,
    /// The output a failing run returns for a check, in place of the default message.
    pub(super) outputs: Mutex<HashMap<CheckName, String>>,
    /// Commits between the commits a test passes, grouped into landings as
    /// [`CheckTipWork`] groups them, when no landing is scripted.
    pub(super) commits: Mutex<Vec<CommitPaths>>,
    pub(super) runs: Mutex<Vec<Run>>,
    /// What each commit's listing could not list.
    pub(super) repeated_listings: Mutex<HashSet<String>>,
    pub(super) unlisted: Mutex<HashMap<Commit, Vec<Unlisted>>>,
    /// Train witnesses each listing reports as no longer named by its family's complete listing.
    pub(super) dropped_witnesses: Mutex<Vec<CheckName>>,
    /// The families every listing reports its commit's manifests declare.
    pub(super) declared_families: Mutex<std::collections::BTreeSet<String>>,
    /// Checks whose incomplete runs carry no reason, as when no landing tree was free.
    pub(super) unreasoned: Mutex<HashSet<CheckName>>,
    /// `(commit, check)` pairs whose family listed cleanly at `commit` without listing `check`.
    pub(super) not_listed: Mutex<HashSet<(Commit, CheckName)>>,
    /// Makes `landings` fail, as when git cannot walk the range.
    pub(super) landings_fail: Mutex<bool>,
    /// Checks that a failed build of the named product kept from running.
    pub(super) unbuilt: Mutex<HashMap<CheckName, String>>,
    /// Checks whose family needs the named product. A run asks `ctx.builds` for it in the tree
    /// [`tree_at`] names, and a failed build reaches the round through `tip_runs`, as one in
    /// the real work does.
    pub(super) products: Mutex<HashMap<CheckName, String>>,
    /// How many families a round may run at once; 0 means the default of one.
    pub(super) parallel: Mutex<usize>,
    /// The runs under way, and the most that were under way at once. With `parallel` set, a
    /// run waits up to two seconds for the others to start.
    pub(super) active: Mutex<(usize, usize)>,
    pub(super) wake: Condvar,
    /// Each family's `tip_claim_seconds`.
    pub(super) tip_claim_seconds: Mutex<BTreeMap<String, f64>>,
    /// Each family's `covered_by`.
    pub(super) covered_by: Mutex<BTreeMap<String, String>>,
    pub(super) defer_platforms: Mutex<BTreeMap<String, Vec<ignite_core::config::Os>>>,
    /// The class each run saw from the thread's current activity.
    pub(super) classes: Mutex<Vec<Option<ignite_core::protocol::Class>>>,
    /// Each check run, with whether the round ran it before `master` moves.
    pub(super) pre_move: Mutex<Vec<(CheckName, bool)>>,
    /// What the round scores its checks by, for the tip budget; `None` runs every check before
    /// `master` moves.
    pub(super) scoring: Mutex<Option<crate::checks::Scoring>>,
    /// The families of the checks each scoring was asked for, whose records the real work reads
    /// from the hub.
    pub(super) scored_families: Mutex<Vec<BTreeSet<String>>>,
    /// How many rounds read every family's record while they listed.
    pub(super) record_reads: Mutex<usize>,
    /// Where `master` was when each run started, with the checks it ran.
    pub(super) masters: Mutex<Vec<(Vec<CheckName>, Commit)>>,
    /// The checks each commit's listing finds switched off.
    pub(super) off: Mutex<HashMap<Commit, Vec<TipCheck>>>,
    /// Makes `check_states` fail, as when the hub cannot be reached.
    pub(super) states_down: Mutex<bool>,
    /// Checks with a recorded product-defect catch outside `[rules] budgets`.
    pub(super) proven: Mutex<BTreeSet<CheckName>>,
    /// Called when the round starts listing a phase.
    pub(super) before_listing: Mutex<Option<BeforeListing>>,
    /// Called before each listing that holds a costly family whole.
    pub(super) before_whole: Mutex<Option<BeforeBatches>>,
    /// Families listed by each `checks` / `candidate_checks` call, in order.
    pub(super) listed_families: Mutex<Vec<BTreeSet<String>>>,
    pub(super) listing_errors: Mutex<HashMap<MachineId, ignite_core::traits::Error>>,
    /// Called when a family's batches start, before the first claim, where the real work
    /// builds and lists the family.
    pub(super) before_batches: Mutex<HashMap<String, BeforeBatches>>,
    /// What [`TipWork::replay_waits`] answers.
    pub(super) replay_waits: std::sync::atomic::AtomicBool,
    /// Whether the waiting replay stops waiting once a round has seen it, as when it takes the
    /// tree that round gives up.
    pub(super) replay_is_served: std::sync::atomic::AtomicBool,
    /// Called once, when a run at the commit starts, as when a landing moves the tip while the
    /// check runs.
    pub(super) on_run: Mutex<HashMap<Commit, BeforeBatches>>,
    /// Called once, when a run for the named family at the commit starts.
    pub(super) on_family_run: Mutex<HashMap<(Commit, String), BeforeBatches>>,
    /// Commits whose batches run like a check that never ends on its own: each runs until the
    /// round raises the family's stop flag or someone stops the round, as the real executor
    /// ends a batch's processes, and records nothing. One that is not stopped within [`UNTIL_STOPPED_LIMIT`] gives up.
    pub(super) until_stopped: Mutex<HashSet<Commit>>,
    /// Called once, when a claimed batch at such a commit starts to wait to be stopped.
    pub(super) once_waiting: Mutex<Option<BeforeBatches>>,
    /// Families whose whole listing is costly. A sweep that names edited files for one lists only
    /// its checks that read those files.
    pub(super) costly: Mutex<BTreeSet<String>>,
    /// When each costly family was last listed whole. It outlives a verifier, as the machine's
    /// store of listings does.
    pub(super) listed_whole: Mutex<BTreeMap<String, Timestamp>>,
    /// The costly families each listing held in part.
    pub(super) listed_partly: Mutex<Vec<BTreeSet<String>>>,
    /// How many batches at an [`FakeWork::until_stopped`] commit the round stopped.
    pub(super) stopped: Mutex<usize>,
}

/// How long a batch at an [`FakeWork::until_stopped`] commit waits for the stop flag. Only a
/// round that never stops it waits this long, and the test then fails on `stopped`.
const UNTIL_STOPPED_LIMIT: Duration = Duration::from_secs(60);

/// What [`FakeWork::before_batches`] calls for one family.
pub(super) type BeforeBatches = Arc<dyn Fn() + Send + Sync>;

type BeforeListing = Arc<dyn Fn(ListingPhase) + Send + Sync>;

impl FakeWork {
    pub(super) fn set_proven(&self, check: &CheckName) {
        self.proven.lock().unwrap().insert(check.clone());
    }

    pub(super) fn listed(&self, at: &Commit) -> Vec<TipCheck> {
        self.checks
            .lock()
            .unwrap()
            .get(at)
            .cloned()
            .unwrap_or_default()
    }

    pub(super) fn set_checks(&self, at: &Commit, checks: Vec<TipCheck>) {
        self.checks.lock().unwrap().insert(at.clone(), checks);
    }

    /// Switches `check` off in the listing at `at`, as the hub's flaky switch does.
    pub(super) fn switch_off(&self, at: &Commit, check: &CheckName) {
        let mut checks = self.checks.lock().unwrap();
        let listed = checks.entry(at.clone()).or_default();
        let index = listed.iter().position(|c| c.check == *check).unwrap();
        let off = listed.remove(index);
        self.off
            .lock()
            .unwrap()
            .entry(at.clone())
            .or_default()
            .push(off);
    }

    pub(super) fn set_outcome(&self, at: &Commit, check: &CheckName, outcome: Outcome) {
        self.outcomes
            .lock()
            .unwrap()
            .insert((at.clone(), check.clone()), outcome);
    }

    /// Makes a run at `at` that may reuse the cache report `outcome` for `check`, while an
    /// uncached run reports what [`FakeWork::set_outcome`] set.
    pub(super) fn set_cached_outcome(&self, at: &Commit, check: &CheckName, outcome: Outcome) {
        self.cached_outcomes
            .lock()
            .unwrap()
            .insert((at.clone(), check.clone()), outcome);
    }

    pub(super) fn add_landing(&self, ticket_id: &str, commits: &[&str], paths: &[&str]) {
        self.landings.lock().unwrap().push(TipLanding {
            ticket: Some(ticket(ticket_id)),
            commits: commits.iter().map(|c| commit(c)).collect(),
            paths: paths.iter().map(|p| (*p).to_owned()).collect(),
            gated_base: None,
        });
    }

    pub(super) fn add_commit(&self, sha: &str, paths: &[&str]) {
        self.commits.lock().unwrap().push(CommitPaths {
            commit: commit(sha),
            paths: paths.iter().map(|p| (*p).to_owned()).collect(),
        });
    }

    pub(super) fn set_output(&self, check: &CheckName, output: &str) {
        self.outputs
            .lock()
            .unwrap()
            .insert(check.clone(), output.to_owned());
    }

    /// Launches a command as the real work does, `list` to list families and `run` with a
    /// results file to run checks.
    fn launch(ctx: &Context, command: &str) {
        let env = if command == "run" {
            vec![("IGNITE_RESULTS".to_owned(), "/dev/null".to_owned())]
        } else {
            Vec::new()
        };
        ctx.launcher.run(&CommandSpec {
            args: vec![command.to_owned()],
            cwd: PathBuf::from("/repo"),
            env,
            class: Class::Tip,
            cores: 1,
            resources: Vec::new(),
            grows: false,
            tree: None,
            ticket: None,
            hang_limit_s: None,
            reserve: None,
        });
    }

    pub(super) fn runs(&self) -> Vec<Run> {
        self.runs.lock().unwrap().clone()
    }
}

impl FakeWork {
    fn listing(
        &self,
        at: &Commit,
        phase: ListingPhase,
        witnesses: &BTreeSet<CheckName>,
        filter: FamilyFilter<'_>,
    ) -> TipSet {
        let mut listed = self.listed(at);
        let partial = filter.narrowed().map_or_else(BTreeSet::new, |n| {
            listed.retain(|c| {
                n.edited.get(&c.family).is_none_or(|p| {
                    touches(p, &c.inputs) || (n.required && witnesses.contains(&c.check))
                })
            });
            n.edited.keys().cloned().collect()
        });
        let off = self.off.lock().unwrap();
        let off = off.get(at).map_or_default(Vec::as_slice);
        let builds: HashSet<String> = listed
            .iter()
            .chain(off)
            .filter(|c| c.is_build())
            .map(|c| c.family.clone())
            .collect();
        let allowed = |family: &str| filter.includes(family, builds.contains(family));
        let matches = |check: &TipCheck| {
            phase.includes(check.is_build())
                && allowed(&check.family)
                && match phase {
                    ListingPhase::Build => check.runnable,
                    ListingPhase::PeerBuild => !check.runnable,
                    ListingPhase::All | ListingPhase::Other => true,
                }
        };
        let unlisted: Vec<crate::tip::Unlisted> = self
            .unlisted
            .lock()
            .unwrap()
            .get(at)
            .into_iter()
            .flatten()
            .filter(|m| phase.includes(builds.contains(m.family.as_str())) && allowed(&m.family))
            .filter(|missing| match phase {
                ListingPhase::Build => missing.reportable,
                ListingPhase::PeerBuild => !missing.reportable,
                ListingPhase::All | ListingPhase::Other => true,
            })
            .cloned()
            .collect();
        let checks: Vec<TipCheck> = listed.into_iter().filter(matches).collect();
        let off: Vec<TipCheck> = off.iter().filter(|check| matches(check)).cloned().collect();
        let mut authoritative_listings: BTreeMap<String, std::collections::BTreeSet<CheckName>> =
            BTreeMap::new();
        for check in checks.iter().chain(&off) {
            if !unlisted
                .iter()
                .any(|u: &crate::tip::Unlisted| u.family == check.family)
                && !partial.contains(&check.family)
            {
                authoritative_listings
                    .entry(check.family.clone())
                    .or_default()
                    .insert(check.check.clone());
            }
        }
        TipSet {
            repeated_listings: self.repeated_listings.lock().unwrap().clone(),
            partial,
            defer_platforms: self.defer_platforms.lock().unwrap().clone(),
            off,
            unlisted,
            checks,
            authoritative_listings,
            declared_families: self.declared_families.lock().unwrap().clone(),
            dropped_witnesses: self
                .dropped_witnesses
                .lock()
                .unwrap()
                .iter()
                .filter(|c| allowed(c.family()))
                .cloned()
                .collect(),
        }
    }
}

impl TipWork for FakeWork {
    fn replay_waits(&self) -> bool {
        use std::sync::atomic::Ordering::SeqCst;
        if self.replay_is_served.load(SeqCst) {
            return self.replay_waits.swap(false, SeqCst);
        }
        self.replay_waits.load(SeqCst)
    }

    fn candidate_history(&self, ctx: &Context, from: &Commit, to: &Commit) -> Result<Vec<Commit>> {
        if let Some(commits) = self
            .histories
            .lock()
            .unwrap()
            .get(&(from.clone(), to.clone()))
        {
            return Ok(commits.clone());
        }
        Ok(self
            .landings(ctx, from, to)?
            .into_iter()
            .flat_map(|g| g.commits)
            .collect())
    }

    fn staging_gate(
        &self,
        _ctx: &Context,
        commit: &Commit,
        leased: &dyn Fn(),
    ) -> Result<Option<Vec<CheckName>>> {
        leased();
        self.gated.lock().unwrap().push(commit.clone());
        // Unlocked before it runs, so an event can say what happens during the next gate.
        let race = self.during_gate.lock().unwrap().take();
        if let Some(race) = race {
            race();
        }
        Ok((!*self.gate_fails.lock().unwrap()).then(Vec::new))
    }

    fn copy_gate(
        &self,
        ctx: &Context,
        commit: &Commit,
        changed: &[String],
        earlier: &mut CopyGates,
    ) -> Result<Option<Vec<CheckName>>> {
        let carried = earlier.carried(ctx, commit, changed)?;
        let checks = self.checks.lock().unwrap().get(commit).cloned();
        let judged = checks
            .unwrap_or_default()
            .into_iter()
            .filter(|c| {
                carried
                    .as_ref()
                    .is_none_or(|k| touches(&k.moved, &c.inputs))
            })
            .map(|c| c.check)
            .collect();
        self.copy_judged.lock().unwrap().push(judged);
        let gated = self.staging_gate(ctx, commit, &|| ())?;
        if gated.is_some() {
            earlier.note_passed(commit, changed, crate::checks::GateRun::default());
        }
        Ok(gated)
    }

    fn checks(&self, ctx: &Context, at: &Commit, phase: ListingPhase) -> Result<TipSet> {
        self.candidate_checks(
            ctx,
            at,
            phase,
            &BTreeSet::new(),
            &BTreeSet::new(),
            FamilyFilter::All,
            true,
        )
    }

    fn candidate_checks(
        &self,
        ctx: &Context,
        at: &Commit,
        phase: ListingPhase,
        witnesses: &BTreeSet<CheckName>,
        _off_platforms: &BTreeSet<ignite_core::config::Os>,
        filter: FamilyFilter<'_>,
        _urgent: bool,
    ) -> Result<TipSet> {
        // The lock is freed first, because a train round lists two phases at once.
        let before = self.before_listing.lock().unwrap().clone();
        if let Some(before) = before {
            before(phase);
        }
        if let Some(error) = self.listing_errors.lock().unwrap().get(&ctx.machine) {
            return Err(error.clone());
        }
        let listing = self.listing(at, phase, witnesses, filter);
        let costly = self.costly.lock().unwrap().clone();
        let whole = |family: &String| listing.authoritative_listings.contains_key(family);
        let before = self.before_whole.lock().unwrap().clone();
        if let Some(before) = before.filter(|_| costly.iter().any(whole)) {
            before();
            if crate::steps::stop_requested() {
                return Err(ignite_core::traits::Error::Conflict(
                    "the listing was stopped".into(),
                ));
            }
        }
        let families: BTreeSet<String> = listing
            .checks
            .iter()
            .chain(&listing.off)
            .map(|c| c.family.clone())
            .chain(listing.unlisted.iter().map(|u| u.family.clone()))
            .collect();
        self.listed_families.lock().unwrap().push(families);
        self.listed_partly
            .lock()
            .unwrap()
            .push(listing.partial.clone());
        for family in self.costly.lock().unwrap().iter() {
            if listing.authoritative_listings.contains_key(family) {
                let mut whole = self.listed_whole.lock().unwrap();
                whole.insert(family.clone(), ctx.clock.now());
            }
        }
        // The build step lists only the families declared `builds = true`, so with none there is
        // no command to run.
        let lists = match phase {
            ListingPhase::PeerBuild => false,
            ListingPhase::Build => listing.checks.iter().any(TipCheck::is_build),
            ListingPhase::All | ListingPhase::Other => true,
        };
        if lists {
            Self::launch(ctx, "list");
        }
        Ok(listing)
    }

    fn read_records(&self, _ctx: &Context, _from: &Commit, _target: crate::tip::BatchTarget<'_>) {
        *self.record_reads.lock().unwrap() += 1;
    }

    fn edited_families(&self, _ctx: &Context, _from: &Commit, _to: &Commit) -> BTreeSet<String> {
        self.scoring
            .lock()
            .unwrap()
            .as_ref()
            .map_or_default(|scoring| {
                scoring
                    .checks
                    .iter()
                    .filter(|record| record.edited)
                    .map(|record| record.check.family().to_owned())
                    .collect()
            })
    }

    fn edited_checks(
        &self,
        _ctx: &Context,
        _from: &Commit,
        _to: &Commit,
        _checks: &[TipCheck],
    ) -> Option<HashSet<CheckName>> {
        let scoring = self.scoring.lock().unwrap();
        let records = scoring.iter().flat_map(|scoring| &scoring.checks);
        Some(
            records
                .filter(|record| record.edited)
                .map(|record| record.check.clone())
                .collect(),
        )
    }

    fn costly_listings(&self) -> BTreeSet<String> {
        self.costly.lock().unwrap().clone()
    }

    fn listed_whole_at(&self, family: &str) -> Option<Timestamp> {
        self.listed_whole.lock().unwrap().get(family).copied()
    }

    fn changed_paths(&self, ctx: &Context, from: &Commit, to: &Commit) -> Result<Vec<String>> {
        let landings = self.landings(ctx, from, to)?;
        Ok(landings.into_iter().flat_map(|l| l.paths).collect())
    }

    fn after_master_families(&self) -> BTreeSet<String> {
        let scoring = self.scoring.lock().unwrap();
        let records = scoring.iter().flat_map(|scoring| &scoring.checks);
        records
            .filter(|record| record.held)
            .map(|record| record.check.family().to_owned())
            .collect()
    }

    /// Every check switched off at any commit is `Off` at the hub, as the hub's switch is not
    /// kept per commit; the hub reports no state for the others.
    fn check_states(
        &self,
        _ctx: &Context,
        family: &str,
    ) -> Result<HashMap<CheckName, ignite_core::protocol::hub::CheckState>> {
        if *self.states_down.lock().unwrap() {
            return Err(ignite_core::traits::Error::Unreachable(
                "the hub is unreachable".to_owned(),
            ));
        }
        Ok(self
            .off
            .lock()
            .unwrap()
            .values()
            .flatten()
            .filter(|check| check.family == family)
            .map(|check| {
                (
                    check.check.clone(),
                    ignite_core::protocol::hub::CheckState::Off,
                )
            })
            .collect())
    }

    fn cached_checks(&self, _ctx: &Context, at: &Commit) -> Result<Option<CachedTipSet>> {
        let known = self.checks.lock().unwrap().contains_key(at)
            && !self.cold_listings.lock().unwrap().contains(at);
        Ok(known.then(|| CachedTipSet {
            listing: self.listing(at, ListingPhase::All, &BTreeSet::new(), FamilyFilter::All),
            covered_by: self.covered_by(),
        }))
    }

    fn parallel(&self) -> usize {
        (*self.parallel.lock().unwrap()).max(1)
    }

    fn scoring(
        &self,
        _ctx: &Context,
        _from: &Commit,
        _to: &Commit,
        checks: &[&TipCheck],
    ) -> Option<crate::checks::Scoring> {
        let families = checks.iter().map(|check| check.family.clone()).collect();
        self.scored_families.lock().unwrap().push(families);
        self.scoring.lock().unwrap().clone()
    }

    fn tip_claim_seconds(&self) -> BTreeMap<String, f64> {
        self.tip_claim_seconds.lock().unwrap().clone()
    }

    fn covered_by(&self) -> BTreeMap<String, String> {
        self.covered_by.lock().unwrap().clone()
    }

    fn run_batches(
        &self,
        ctx: &Context,
        target: super::super::BatchTarget<'_>,
        family: &str,
        batches: &[(u32, Vec<CheckName>)],
        callbacks: &crate::checks::BatchCallbacks<'_>,
        pre_move: bool,
    ) -> (Vec<TipRun>, usize) {
        let at = target.commit;
        let before = self.before_batches.lock().unwrap().get(family).cloned();
        if let Some(before) = before {
            before();
        }
        let mut runs = Vec::new();
        let mut ran = 0;
        for (batch, names) in batches {
            if (callbacks.claim)(*batch) {
                ran += 1;
                if self.until_stopped.lock().unwrap().contains(at) {
                    let stop = callbacks.stop.expect("a round's batches carry a stop flag");
                    let waiting = self.once_waiting.lock().unwrap().take();
                    if let Some(waiting) = waiting {
                        waiting();
                    }
                    let started = std::time::Instant::now();
                    let stopped = || {
                        stop.load(std::sync::atomic::Ordering::SeqCst)
                            || crate::steps::stop_requested()
                    };
                    while !stopped() && started.elapsed() < UNTIL_STOPPED_LIMIT {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    if stopped() {
                        *self.stopped.lock().unwrap() += 1;
                    }
                    continue;
                }
                let batch_runs = self.run_for_family(ctx, at, Some(family), names, false, pre_move);
                let listed = self.listed(at);
                let failed: Vec<_> = batch_runs
                    .iter()
                    .filter(|run| run.outcome == Outcome::Fail)
                    .filter_map(|run| listed.iter().find(|c| c.runnable && c.check == run.check))
                    .map(|c| c.key.clone())
                    .collect();
                (callbacks.failed)(&failed);
                (callbacks.passed)(&crate::tip::passes(&batch_runs));
                runs.extend(batch_runs);
            }
        }
        (runs, ran)
    }

    fn run(
        &self,
        ctx: &Context,
        at: &Commit,
        checks: &[CheckName],
        rerun: bool,
        pre_move: bool,
    ) -> Vec<TipRun> {
        self.run_for_family(ctx, at, None, checks, rerun, pre_move)
    }

    fn landings(&self, ctx: &Context, from: &Commit, to: &Commit) -> Result<Vec<TipLanding>> {
        // The scripted landings and commits all lie between the commits a test passes.
        assert_ne!(from, to);
        if *self.landings_fail.lock().unwrap() {
            return Err(ignite_core::traits::Error::Io("git failed".to_owned()));
        }
        let commits = self.commits.lock().unwrap().clone();
        if commits.is_empty() {
            let landings = self.landings.lock().unwrap();
            if *self.exact_landing_ranges.lock().unwrap() {
                let start = landings
                    .iter()
                    .position(|landing| landing.last() == Some(from))
                    .map_or(0, |i| i + 1);
                let end = landings
                    .iter()
                    .position(|landing| landing.last() == Some(to))
                    .ok_or_else(|| {
                        ignite_core::traits::Error::Io(format!("no landing ends at {to}"))
                    })?;
                return Ok(landings[start..=end].to_vec());
            }
            Ok(landings.clone())
        } else {
            ticketed_landings(ctx, commits)
        }
    }
    fn proven_checks(&self, rules: &ignite_core::config::Rules) -> BTreeSet<CheckName> {
        self.proven
            .lock()
            .unwrap()
            .iter()
            .filter(|check| !rules.fixes_catch_no_defect(check.as_str()))
            .cloned()
            .collect()
    }
}

/// The family of `checks` when they share one. A culprit probe names its checks, not a family.
fn only_family(checks: &[CheckName]) -> Option<&str> {
    let first = checks.first()?.family();
    checks.iter().all(|c| c.family() == first).then_some(first)
}

impl FakeWork {
    fn all_listed(&self, at: &Commit) -> Vec<TipCheck> {
        let mut listed = self.listed(at);
        listed.extend(
            self.off
                .lock()
                .unwrap()
                .get(at)
                .into_iter()
                .flatten()
                .cloned(),
        );
        listed
    }

    fn run_for_family(
        &self,
        ctx: &Context,
        at: &Commit,
        family: Option<&str>,
        checks: &[CheckName],
        rerun: bool,
        pre_move: bool,
    ) -> Vec<TipRun> {
        self.classes.lock().unwrap().push(crate::steps::class());
        self.pre_move
            .lock()
            .unwrap()
            .extend(checks.iter().map(|c| (c.clone(), pre_move)));
        let hook = self.on_run.lock().unwrap().remove(at);
        if let Some(hook) = hook {
            hook();
        }
        let wanted = *self.parallel.lock().unwrap();
        if wanted > 1 {
            let mut active = self.active.lock().unwrap();
            active.0 += 1;
            active.1 = active.1.max(active.0);
            self.wake.notify_all();
            let (mut active, _) = self
                .wake
                .wait_timeout_while(active, Duration::from_secs(2), |a| a.1 < wanted)
                .unwrap();
            active.0 -= 1;
        }
        let hook = family.or_else(|| only_family(checks)).and_then(|family| {
            self.on_family_run
                .lock()
                .unwrap()
                .remove(&(at.clone(), family.to_owned()))
        });
        if let Some(hook) = hook {
            hook();
        }
        Self::launch(ctx, "run");
        if let Ok(master) = ctx.git.tip(&ctx.config.repository.master) {
            self.masters.lock().unwrap().push((checks.to_vec(), master));
        }
        self.runs
            .lock()
            .unwrap()
            .push((ctx.machine.clone(), at.clone(), checks.to_vec(), rerun));
        let listed = self.all_listed(at);
        let mut runs = Vec::new();
        for check in checks {
            if let Some(unbuilt) = self.failed_product(ctx, at, check, &listed) {
                runs.extend(unbuilt);
                continue;
            }
            let outcome = self.outcome(at, check, rerun);
            let listed = listed.iter().find(|c| c.runnable && c.check == *check);
            if let Some(listed) = listed
                && matches!(outcome, Outcome::Pass | Outcome::Fail)
            {
                let output = (outcome == Outcome::Fail).then(|| format!("{check} failed"));
                ctx.hub
                    .store(&[NewResult {
                        key: listed.key.clone(),
                        outcome,
                        machine: ctx.machine.clone(),
                        record: RecordId(1),
                        output,
                        tail: None,
                        cost: ignite_core::protocol::hub::ResultCost::default(),
                        areas: Vec::new(),
                        stage: None,
                    }])
                    .unwrap();
            }
            runs.push(TipRun {
                check: check.clone(),
                input_hash: listed
                    .filter(|c| {
                        ctx.config.effective_train().is_some() || c.is_build() || c.machine_relative
                    })
                    .map(|c| c.key.hash.clone()),
                advisory: None,
                failure_key: listed
                    .filter(|_| outcome == Outcome::Fail)
                    .map(|c| c.key.clone()),
                outcome,
                output: (self.outputs.lock().unwrap().get(check).cloned())
                    .filter(|_| outcome != Outcome::Pass)
                    .or_else(|| (outcome == Outcome::Fail).then(|| format!("{check} failed"))),
                reason: (outcome == Outcome::Incomplete
                    && !self.unreasoned.lock().unwrap().contains(check)
                    && !self.unbuilt.lock().unwrap().contains_key(check))
                .then(|| {
                    if self
                        .not_listed
                        .lock()
                        .unwrap()
                        .contains(&(at.clone(), check.clone()))
                    {
                        IncompleteReason::NotListed
                    } else {
                        IncompleteReason::Unreported
                    }
                }),
                build: self.unbuilt.lock().unwrap().get(check).cloned(),
            });
        }
        runs
    }
}

impl FakeWork {
    /// The scripted outcome of `check` at `at`: a cached one unless `rerun`, then a run's, then
    /// a pass.
    fn outcome(&self, at: &Commit, check: &CheckName, rerun: bool) -> Outcome {
        let key = (at.clone(), check.clone());
        let cached = (!rerun)
            .then(|| self.cached_outcomes.lock().unwrap().get(&key).copied())
            .flatten();
        cached
            .or_else(|| self.outcomes.lock().unwrap().get(&key).copied())
            .unwrap_or(Outcome::Pass)
    }

    /// The runs of `check` when the build of its product (see [`FakeWork::products`]) fails at
    /// `at`, or `None` when it has none or it builds.
    fn failed_product(
        &self,
        ctx: &Context,
        at: &Commit,
        check: &CheckName,
        listed: &[TipCheck],
    ) -> Option<Vec<TipRun>> {
        let product = self.products.lock().unwrap().get(check).cloned()?;
        let BuildResult::Failed { output, .. } = ctx.builds.ensure(&tree_at(at), &product, &[])
        else {
            return None;
        };
        let listed = listed.iter().find(|c| c.runnable && c.check == *check);
        Some(unbuilt_runs(check, listed, &product, output))
    }
}

/// The tree a run at `at` builds its products in, for scripting [`FakeWork::products`] builds.
pub(super) fn tree_at(at: &Commit) -> TreeId {
    TreeId::new(format!("tip-{at}")).unwrap()
}

/// What the real work reports for `check` when the build of `product` failed with `output`
/// before the check could run: the runner's record, read by `tip_runs`.
fn unbuilt_runs(
    check: &CheckName,
    listed: Option<&TipCheck>,
    product: &str,
    output: PathBuf,
) -> Vec<TipRun> {
    let run = crate::checks::CheckRun {
        outcomes: vec![(check.clone(), Outcome::Incomplete)],
        failures: vec![crate::checks::Failure {
            check: check.clone(),
            outcome: Outcome::Incomplete,
            at: None,
            message: Some(crate::checks::BUILD_FAILED.to_owned()),
            output: None,
            reason: Some(IncompleteReason::BuildFailed),
        }],
        build_failures: vec![(product.to_owned(), output)],
        input_hashes: listed
            .filter(|c| c.is_build())
            .map(|c| (check.clone(), c.key.hash.clone()))
            .into_iter()
            .collect(),
        ..crate::checks::CheckRun::default()
    };
    let family = check.family().to_owned();
    let needs = HashMap::from([(family.clone(), vec![product.to_owned()])]);
    let builds = listed
        .filter(|c| c.is_build())
        .map(|c| c.family.clone())
        .into_iter()
        .collect();
    crate::tip::work::tip_runs(&run, &needs, &builds)
}
