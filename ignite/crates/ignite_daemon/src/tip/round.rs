//! A round of tip verification as the internal verb `tip-round`, run in a verb process of its
//! own, and the tip loop that starts each round and waits for it.
//!
//! Before, the daemon's tip loop ran each round on its own thread, so a restart of the daemon
//! into a new build cut the round off: its commands in landing trees were ended, its claims at
//! the hub lapsed, and the next daemon started the round over. Now:
//!
//! - The loop ([`TipLoop`]) waits on the hub's change feed in the daemon, asks the verifier's
//!   saved memory whether the shared candidate needs a round, and
//!   starts the round with [`Server::start_internal`], which gives it a handle and starts
//!   `ignite internal verb <handle>` (see `server/process.rs`). It then waits on the handle.
//! - The round ([`TipRoundVerb`]) loads the verifier's memory from the local database
//!   (`tip_state`, see `state`), verifies the tip with [`TipVerifier::round_at`], saves the
//!   memory and answers with the tip and its [`TipOutcome`]. Its commands, builds and landing
//!   trees are asked of the daemon through the host protocol (see `crate::host`), and the trees
//!   it leases are owned by its handle, so a restarted daemon keeps them. It renews its own
//!   claims at the hub (see `families`) and moves `master` itself.
//! - A restarted daemon finds the round's verb process alive by its lock and goes on serving
//!   it. Its tip loop finds the running `tip-round` handle ([`Server::running_internal`]) and
//!   waits for it instead of starting another round.
//! - When a round's reply says `master` moved, the loop asks the daemon's self-update to build
//!   the new release (`SelfUpdate::after_master_moved`), as before; a loop that waited for a
//!   round started before a restart does the same with that round's reply.
//! - A shared candidate publishes its search deadline after filing regressions. The loop can
//!   then stop a long probe while leaving the round to report its failed pin to the hub.
//! - For other rounds, the loop checks whether a failed candidate can give way to newer staging,
//!   the hub already selected a replacement, or `master` advanced past its target. A round
//!   that has recorded its failed verdict keeps searching until `master` reaches its target,
//!   every failure recovers, or the selected descendant contains passing repairs for them all.
//!   A round still running its own checks before `master` moves gets a bounded grace window
//!   when a newer candidate appears. The loop keeps its
//!   deadline in the round's verb directory so adoption keeps the same grace. The round yields
//!   immediately when `master` reaches its target, a revert replaces it, or upkeep has frozen landings.
//!
//! A round whose verb process dies is not run again: its handle ends `incomplete`, and the next
//! turn of the loop starts a new round when the tip still needs one.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use ignite_core::ids::{Commit, Handle, Seq};
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::protocol::{
    Class,
    hub::{ResultKey, TipCheckFailures},
};
use ignite_core::time::Timestamp;
use ignite_core::tipround::{TipActivity, TipRoundsWithoutVerdict};
use ignite_core::traits::{Error, Result};

use super::candidate::{ReplacementGrace, Selected};
use super::{TipOutcome, TipVerifier, TipWork, candidate, families};
use super::{ancestor, coverage::Scope, meter};
use crate::handles::Waited;
use crate::idle::IdleJobVerb;
use crate::land::attribution;
use crate::main::NativeSweep;
use crate::server::{Context, Server, Verb, error_reply};
use ignite_core::tipround::shared::train::{Pin, TrainId};

/// The internal verb that runs one round of tip verification.
pub const ROUND_VERB: &str = "tip-round";

/// The last argument of a round that runs a train's portable batches as a helper, after the
/// train ID and generation.
const PORTABLE_ARG: &str = "portable";

/// The last argument, in the same place, of a round that runs checks of a held train.
const HELD_ARG: &str = "held";

/// How long the loop waits on a round's handle between checks for supersession or recovery.
const WAIT_S: u32 = 60;

/// How many of the newest ended rounds a heartbeat looks through for rounds without a verdict.
const ENDS_SCANNED: usize = 200;

/// What a round answers with, in its reply's JSON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundReply {
    pub tip: Commit,
    pub outcome: TipOutcome,
}

/// One round of tip verification at the tip and feed position its request names (see the
/// module documentation).
pub struct TipRoundVerb {
    pub work: Arc<dyn TipWork>,
    /// The Ignite commit that records name.
    pub ignite: String,
    /// This machine's hostname, which the hub's tickets name.
    pub host: String,
    /// The local database that holds the verifier's memory; `None` keeps none.
    pub memory: Option<PathBuf>,
    /// How often a running batch's claim is renewed.
    pub renew_every: Duration,
    clocks: Option<super::meter::Clocks>,
}

impl TipRoundVerb {
    /// Reports only live daemon-owned rounds, including a round adopted across a restart.
    pub fn activity(server: &Server) -> Option<TipActivity> {
        let (handle, request) = server.running_internal(ROUND_VERB)?;
        let (selected, _) = Self::parse(&request?).ok()?;
        let progress_at = server.verb_last_progress(&handle)?;
        Some(TipActivity {
            commit: selected.commit,
            handle,
            progress_at,
        })
    }

    /// Whether a round is verifying a release train here, as its verifier or as a helper that runs
    /// its portable batches. While one does, the machine starts no idle work, no historical
    /// culprit search and no platform sweep that is not overdue. On December 23, 2026 an idle prebuild and such work used 114
    /// core-minutes of one machine during a round of train 33 that got 67.
    pub fn verifies_train(server: &Server) -> bool {
        server
            .running_internal(ROUND_VERB)
            .and_then(|(_, request)| Self::parse(&request?).ok())
            .is_some_and(|(selected, _)| selected.pin.is_some() && selected.recovery.is_none())
    }

    /// The rounds since the newest one that reached a verdict, when they all ended without
    /// one: with an error such as "no landing tree became available", or because their verb
    /// process died. A round stopped because a newer tip replaced it is left out. A machine
    /// whose rounds end this way still reports a live round in [`TipRoundVerb::activity`] each
    /// time the loop starts the next, so the hub needs this to see that nothing is verified.
    pub fn without_verdict(server: &Server) -> Option<TipRoundsWithoutVerdict> {
        let ended = server.handles().ended(ROUND_VERB, ENDS_SCANNED);
        TipRoundsWithoutVerdict::from_newest(ended.into_iter().filter_map(|row| {
            let handle = Handle::new(row.id).ok()?;
            let at = row.finished_at.as_deref()?.parse::<Timestamp>().ok()?;
            let reply = row
                .reply
                .as_deref()
                .and_then(|text| serde_json::from_str::<Reply>(text).ok());
            let line = match reply {
                Some(reply) if reply.exit == Exit::Success => None,
                Some(reply) => Some(first_line(&reply.text)),
                None => Some(format!("{}: the round left no reply", row.state)),
            };
            Some((handle, at, line))
        }))
    }

    pub fn new(
        work: Arc<dyn TipWork>,
        ignite: impl Into<String>,
        host: impl Into<String>,
        memory: Option<PathBuf>,
    ) -> TipRoundVerb {
        TipRoundVerb {
            work,
            ignite: ignite.into(),
            host: host.into(),
            memory,
            renew_every: families::RENEW_EVERY,
            clocks: None,
        }
    }

    /// Measures elapsed and awake time on the machine running the round.
    #[must_use]
    pub fn with_native_clocks(mut self) -> Self {
        self.clocks = Some(super::meter::Clocks::native());
        self
    }

    /// A verifier with the memory the last round saved.
    pub fn verifier(&self) -> TipVerifier {
        let mut verifier = TipVerifier::new(self.work.clone(), self.ignite.clone())
            .with_host(self.host.clone())
            .renewing_claims_every(self.renew_every);
        verifier.clocks.clone_from(&self.clocks);
        let Some(path) = &self.memory else {
            return verifier;
        };
        match ignite_store::local::open(path) {
            Ok(conn) => verifier.with_memory(conn),
            Err(error) => {
                eprintln!("ignite: the tip verifier's memory is not kept: {error}");
                verifier
            }
        }
    }

    /// The request of a round at `tip`, started at feed position `since`, from `cwd`.
    pub fn request(tip: &Commit, since: Seq, cwd: &Path) -> Request {
        Request {
            verb: ROUND_VERB.to_owned(),
            args: vec![tip.to_string(), since.0.to_string()],
            cwd: cwd.to_path_buf(),
            session: None,
            wait_s: 0,
            pid: None,
        }
    }

    pub(super) fn selected_request(selected: &Selected, since: Seq, cwd: &Path) -> Request {
        let mut request = Self::request(&selected.commit, since, cwd);
        if let Some(pin) = &selected.pin {
            request
                .args
                .extend([pin.train.0.to_string(), pin.generation.to_string()]);
            if let Some(operation) = &selected.recovery {
                request
                    .args
                    .push(serde_json::to_string(operation).expect("train operation"));
            } else if selected.portable {
                request.args.push(PORTABLE_ARG.to_owned());
            } else if selected.held {
                request.args.push(HELD_ARG.to_owned());
            }
        } else if let Some(descendant) = &selected.descendant {
            request.args.push(descendant.to_string());
        }
        request
    }

    fn parse(req: &Request) -> Result<(Selected, Seq)> {
        let invalid = || {
            Error::Invalid(format!(
                "`{ROUND_VERB}` takes a commit, a position and optionally a failed descendant or train ID and generation"
            ))
        };
        let [tip, since, tail @ ..] = req.args.as_slice() else {
            return Err(invalid());
        };
        let tip = Commit::new(tip).map_err(|_| invalid())?;
        let since = since.parse::<u64>().map_err(|_| invalid())?;
        let held = matches!(tail, [_, _, op] if op == HELD_ARG);
        let (tail, recovery, portable) = match tail {
            [_, _, op] if op == PORTABLE_ARG => (&tail[..2], None, true),
            [_, _, _] if held => (&tail[..2], None, false),
            [_, _, op] => (
                &tail[..2],
                Some(serde_json::from_str(op).map_err(|_| invalid())?),
                false,
            ),
            _ => (tail, None, false),
        };
        let (descendant, pin) = match tail {
            [] => (None, None),
            [descendant] => (Some(Commit::new(descendant).map_err(|_| invalid())?), None),
            [train, generation] => (
                None,
                Some(Pin {
                    train: TrainId(train.parse().map_err(|_| invalid())?),
                    generation: generation.parse().map_err(|_| invalid())?,
                    head: tip.clone(),
                }),
            ),
            _ => return Err(invalid()),
        };
        Ok((
            Selected {
                commit: tip,
                descendant,
                pin,
                recovery,
                portable,
                held,
            },
            Seq(since),
        ))
    }
}

impl Verb for TipRoundVerb {
    fn name(&self) -> &str {
        ROUND_VERB
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        // Its builds run in the `tip` class, as the tip loop's did.
        crate::steps::set_class(Class::Tip);
        let (selected, since) = match Self::parse(req) {
            Ok(parsed) => parsed,
            Err(error) => return error_reply(&error),
        };
        // The round keeps the tree it first leases at the tip until it ends (see `work::kept`).
        let mut context = ctx.clone();
        crate::manifests::refresh_verifier_policy(&mut context);
        let ctx = &context;
        let tip = selected.commit.clone();
        self.work.begin_round(&tip);
        let _ended = RoundEnd(self.work.as_ref());
        match self.verifier().round_selected(ctx, &selected, since) {
            Ok(outcome) => {
                let text = format!("tip {tip}: {outcome:?}");
                let json = serde_json::to_value(RoundReply { tip, outcome }).ok();
                Reply {
                    exit: Exit::Success,
                    text,
                    json,
                    handle: None,
                }
            }
            Err(error) => error_reply(&error),
        }
    }
}

/// Ends the round's work when the round returns or panics, so the tree it kept is freed.
struct RoundEnd<'a>(&'a dyn TipWork);

impl Drop for RoundEnd<'_> {
    fn drop(&mut self) {
        self.0.end_round();
    }
}

/// The first line of a reply's text with its spacing collapsed, and the label `error_reply` puts
/// in front followed by a colon: "conflict: no landing tree became available for the check run".
fn first_line(text: &str) -> String {
    let line = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for label in ["conflict", "offline", "failed"] {
        if let Some(rest) = line
            .strip_prefix(label)
            .and_then(|rest| rest.strip_prefix(' '))
        {
            return format!("{label}: {rest}");
        }
    }
    line
}

/// The tip loop's side: waits on the feed, starts each round in a verb process and waits for
/// it (see the module documentation).
pub struct TipLoop {
    pub server: Arc<Server>,
    /// The round, which runs on a thread of the daemon when no verb process can be started.
    pub verb: Arc<TipRoundVerb>,
    /// The feed position already seen.
    since: Seq,
    /// Whether to check for new work without waiting on the feed.
    retry_now: bool,
    /// How long to wait on a round's handle between checks for supersession or recovery.
    poll_every: Duration,
}

impl TipLoop {
    pub fn new(server: Arc<Server>, verb: Arc<TipRoundVerb>) -> TipLoop {
        let since = verb.verifier().since();
        TipLoop {
            server,
            verb,
            since,
            retry_now: false,
            poll_every: Duration::from_secs(u64::from(WAIT_S)),
        }
    }

    #[cfg(test)]
    pub(crate) fn poll_every(mut self, every: Duration) -> Self {
        self.poll_every = every;
        self
    }

    /// One turn of the loop: waits for a round still running from before a restart, or else
    /// waits up to `wait_s` for the feed to show a change and runs a round at the shared
    /// candidate if it needs one. Returns the tip a round verified and how it ended, or
    /// `None` when there was nothing to verify.
    pub fn turn(&mut self, ctx: &Context, wait_s: u32) -> Result<Option<(Commit, TipOutcome)>> {
        if let Some((handle, request)) = self.server.running_internal(ROUND_VERB) {
            crate::steps::step(format!("waiting for tip round {handle}"));
            let target = request.and_then(|request| TipRoundVerb::parse(&request).ok());
            let selected = target.as_ref().map(|(selected, _)| selected);
            return self
                .wait(
                    ctx,
                    &handle,
                    selected.map(|selected| &selected.commit),
                    selected.and_then(Selected::watched_pin),
                    Duration::ZERO,
                )
                .map(Some);
        }
        crate::steps::step("waiting for a tip to verify");
        // Poll even without new feed events so the oldest receipt can cross its deadline.
        let wait_s = if ctx.config.effective_candidate().is_some() {
            wait_s.min(WAIT_S)
        } else {
            wait_s
        };
        let batch = ctx
            .hub
            .feed(self.since, if self.retry_now { 0 } else { wait_s })?;
        self.since = self.since.max(batch.seq);
        if let Some(emergency) = self.server.emergency_pausing_loops() {
            crate::steps::step(format!(
                "tip verification paused by emergency {}",
                emergency.ticket
            ));
            self.retry_now = false;
            return Ok(None);
        }
        let Some(selected) = self.verb.verifier().next_candidate(ctx)? else {
            self.retry_now = false;
            return Ok(None);
        };
        let request = TipRoundVerb::selected_request(&selected, self.since, &ctx.repo);
        let tip = &selected.commit;
        let handle = self.server.start_internal(self.verb.clone(), request);
        crate::steps::step(format!("verifying tip {tip} in {handle}"));
        let pin = selected.watched_pin();
        self.wait(ctx, &handle, Some(tip), pin, self.poll_every)
            .map(Some)
    }

    /// Waits for the round and reads its reply. An adopted round can already be obsolete,
    /// so its first wait only checks whether it has finished. A round that verifies the train
    /// generation `pin`, or searches for its culprits, is stopped once the hub has moved the train off it (see
    /// `train::train_moved`), and the next turn looks for work at once.
    fn wait(
        &mut self,
        ctx: &Context,
        handle: &Handle,
        target: Option<&Commit>,
        pin: Option<&Pin>,
        mut wait: Duration,
    ) -> Result<(Commit, TipOutcome)> {
        let handles = self.server.handles();
        let mut interrupted = None;
        let mut train_moved = false;
        // Unset, so that the first record counts as progress. The round is already running, and
        // may have recorded its latest progress before this loop first looks.
        let mut progress_at = None;
        let grace_file = self
            .server
            .verb_folder(handle)
            .map(|folder| folder.join("replacement-grace.json"));
        let mut grace = grace_file.as_deref().and_then(candidate::load_grace);
        let reply = loop {
            Self::stop_idle_work(&self.server);
            match handles.wait_for(handle, wait, None) {
                Waited::Running(_) => {
                    wait = self.poll_every;
                    // A sweep at `master` can take hours, so the loop is stuck only when the
                    // round it waits for stops making progress.
                    let latest = self.server.verb_last_progress(handle);
                    if latest != progress_at {
                        progress_at = latest;
                        crate::steps::progressed();
                    }
                    if interrupted.is_none()
                        && let Some(pin) = pin
                        && let Some(by) = super::train::train_moved(ctx, pin)
                        && self.ask_stop(handle)
                    {
                        eprintln!("ignite: the hub moved the train off {handle}'s generation");
                        interrupted = Some((pin.head.clone(), TipOutcome::Superseded { by }));
                        train_moved = true;
                    }
                    if interrupted.is_none()
                        && let Some(tip) = target
                    {
                        let previous = grace.clone();
                        let outcome = self.interruption(ctx, tip, handle, &mut grace);
                        if grace != previous
                            && let Some(path) = &grace_file
                            && let Err(error) = candidate::save_grace(path, grace.as_ref())
                        {
                            eprintln!(
                                "ignite: cannot save the replacement grace of {handle}: {error}"
                            );
                        }
                        if let Some(outcome) = outcome
                            && self.stop_round(handle, &outcome)
                        {
                            interrupted = Some((tip.clone(), outcome));
                        }
                    }
                }
                Waited::Done(reply) | Waited::Interrupted(reply) => break reply,
                Waited::Unknown => {
                    return Err(Error::NotFound(format!("the tip round {handle}")));
                }
            }
        };
        handles.delivered(handle);
        let read = reply
            .json
            .clone()
            .and_then(|json| serde_json::from_value::<RoundReply>(json).ok());
        let finished = match read {
            Some(RoundReply { tip, outcome }) => Ok((tip, outcome)),
            None if let Some(interrupted) = interrupted => Ok(interrupted),
            None => Err(Error::Conflict(format!("{handle}: {}", reply.text))),
        };
        self.retry_now = train_moved
            || matches!(
                finished,
                Ok((
                    _,
                    TipOutcome::Failed { .. }
                        | TipOutcome::Recovered
                        | TipOutcome::Superseded { .. }
                ))
            );
        finished
    }

    /// Stops the idle job, the idle platform sweep and the historical culprit search that were
    /// already running when a round began to verify a train here, so that none starts another
    /// command beside it. Each keeps what it finished and is offered again later: a search's
    /// finished probes are cached results, and the hub keeps the search queued. On December 23,
    /// 2026 a platform build of 22 minutes and two client families ran as idle work around the
    /// start of a late round of train 34. The next morning searches built for 34 minutes beside
    /// the first round of train 35. An overdue sweep goes on, on the one core that the round
    /// leaves it.
    pub(crate) fn stop_idle_work(server: &Server) {
        if !TipRoundVerb::verifies_train(server) {
            return;
        }
        let job = server.running_internal(IdleJobVerb::NAME);
        let search = server.running_internal(attribution::NAME);
        let sweep = server
            .running_internal(NativeSweep::NAME)
            .filter(|(_, request)| {
                request
                    .as_ref()
                    .and_then(NativeSweep::assignment)
                    .is_some_and(|(_, reserve)| !reserve)
            });
        for (handle, _) in job.into_iter().chain(search).chain(sweep) {
            let running = server.steps().by_handle(&handle);
            if running.is_some_and(|activity| {
                !activity.stop_requested() && activity.request_stop().is_ok()
            }) {
                eprintln!("ignite: stopped idle work {handle}: a train verifies on this machine");
            }
        }
    }

    fn stop_round(&self, handle: &Handle, outcome: &TipOutcome) -> bool {
        if matches!(outcome, TipOutcome::Failed { .. }) {
            // Stop the probe's commands, but let the verifier send its terminal
            // report. Killing the verb process would leave this platform pinned.
            return self.ask_stop(handle);
        }
        self.server.stop_internal(handle)
    }

    /// Asks the round to stop: its commands end, and the round itself returns and reports.
    fn ask_stop(&self, handle: &Handle) -> bool {
        self.server
            .steps()
            .by_handle(handle)
            .is_some_and(|activity| activity.request_stop().is_ok())
    }

    /// Why the loop stops the running round, if it should.
    ///
    /// A newer candidate does not stop a round that has recorded its failed verdict and is
    /// searching for culprits. On 2026-11-25 landings arrived every 10 to 20 minutes while
    /// rounds took 30 or more, so the newer candidate that stopped each search also failed and
    /// was stopped in turn. For 16 hours no search finished: the hub filed regressions with no
    /// culprit, nothing was reverted, and `promote_ancestor` never moved `master` to the
    /// commits before the culprits, while 75 product commits waited. The search's range ends
    /// at the failed tip, so a newer tip does not change its answer, and a revert is built on
    /// the newest `staging` anyway. `master` reaching the tip, or the failed checks passing,
    /// still ends the search, as does a selected descendant that contains a landed repair
    /// with a passing gate result for each recorded failure.
    ///
    /// A round still running its own checks before `master` moves gets a bounded grace window
    /// when a newer candidate appears, and yields immediately when `master` reaches its target,
    /// a revert replaces it, or upkeep has frozen landings, for the reason given at
    /// `candidate::ends_checks`.
    fn interruption(
        &self,
        ctx: &Context,
        tip: &Commit,
        handle: &Handle,
        grace: &mut Option<ReplacementGrace>,
    ) -> Option<TipOutcome> {
        let verifier = self.verb.verifier();
        if ctx.config.effective_candidate().is_some() {
            let search = verifier.search.as_ref()?;
            if !search.matches(tip, handle) || verifier.require_search(ctx).is_ok() {
                return None;
            }
            // Polling staging can take long enough for the verb to have started a revert.
            let current = self.verb.verifier();
            return current
                .search
                .as_ref()?
                .matches(tip, handle)
                .then(|| TipOutcome::Failed {
                    checks: search
                        .failures
                        .checks
                        .iter()
                        .map(|key| key.check.clone())
                        .collect(),
                    promoted: None,
                });
        }
        match self.superseding_tip(ctx, tip) {
            Ok(Some(by)) => {
                let is_searching = searching(&verifier, tip, handle);
                let is_checking = !is_searching && checking(&verifier, tip, handle);
                let grace_done = is_checking && candidate::checking_superseded(ctx, &by, grace);
                if !is_checking {
                    *grace = None;
                }
                if master_reached(ctx, tip).is_some()
                    || (!is_searching && (!is_checking || grace_done))
                    || (is_searching
                        && verifier.repaired_by(ctx, tip, &by, handle).unwrap_or(false)
                        && candidate::replacement(ctx, tip).as_ref() == Some(&by))
                {
                    return Some(TipOutcome::Superseded { by });
                }
            }
            Ok(None) => *grace = None,
            // A failed hub read does not tell us whether this replacement is still selected.
            Err(_) => {}
        }
        verifier
            .failure_recovered(ctx, tip, Some(handle))
            .then_some(TipOutcome::Recovered)
    }

    /// A round can spend hours waiting for checks or searching for a culprit. A running
    /// loop can select the successor itself once the hub lets the candidate advance.
    fn superseding_tip(&self, ctx: &Context, target: &Commit) -> Result<Option<Commit>> {
        if let Some(master) = master_reached(ctx, target) {
            return Ok((master != *target).then_some(master));
        }
        let Some(selected) = ctx.hub.tip_candidate()? else {
            return Ok(None);
        };
        if selected.commit != *target {
            return Ok(Some(selected.commit));
        }
        if !selected.retry_on_new_tip && selected.failed_descendant().is_none() {
            return Ok(None);
        }
        Ok(self
            .verb
            .verifier()
            .next_candidate(ctx)?
            .map(|selected| selected.commit)
            .filter(|tip| tip != target))
    }
}

/// `master` when it has reached `target` or moved past it.
pub(super) fn master_reached(ctx: &Context, target: &Commit) -> Option<Commit> {
    ctx.git
        .tip(&ctx.config.repository.master)
        .ok()
        .filter(|master| master == target || ctx.git.is_ancestor(target, master).unwrap_or(false))
}

/// Whether the round `handle` has recorded a failed verdict at `tip` and gone on to search for
/// culprits, revert and promote an ancestor (see `verify`, which saves the failure first).
fn searching(verifier: &TipVerifier, tip: &Commit, handle: &Handle) -> bool {
    verifier
        .failed
        .as_ref()
        .is_some_and(|failed| failed.commit == *tip && failed.round.as_ref() == Some(handle))
}

/// Whether the round `handle` is running its own checks at `tip` before `master` moves (see
/// `verify`, which saves this before the round starts them).
fn checking(verifier: &TipVerifier, tip: &Commit, handle: &Handle) -> bool {
    verifier
        .checking
        .as_ref()
        .is_some_and(|at| at.commit == *tip && at.round.as_ref() == Some(handle))
}

/// Leaves a stopped round before it treats interrupted checks as missing or failing.
pub(super) fn require_running() -> Result<()> {
    if crate::steps::stop_requested() {
        return Err(Error::Conflict("the tip round was stopped".to_owned()));
    }
    Ok(())
}

/// One wall-clock allowance across all ranges, including fresh boundary probes.
/// Like the grace for replacing a checking round, it leaves time for short searches.
pub(super) const SEARCH_SECONDS: f64 = 15.0 * 60.0;

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct CandidateSearch {
    failures: TipCheckFailures,
    deadline: Timestamp,
    // The supervising daemon may have reloaded its policy since this round began.
    #[serde(default)]
    train: bool,
    round: Option<Handle>,
}

impl CandidateSearch {
    fn matches(&self, tip: &Commit, handle: &Handle) -> bool {
        self.failures.commit == *tip && self.round.as_ref() == Some(handle)
    }
}

impl TipVerifier {
    /// Only publish the search after filing failures. Clear it before starting a
    /// revert so the loop cannot mistake a preflight for a historical probe.
    pub(super) fn during_search<T>(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        checks: Vec<ResultKey>,
        deadline: Timestamp,
        search: impl FnOnce(&Self) -> Result<T>,
    ) -> Result<T> {
        self.search = Some(CandidateSearch {
            failures: TipCheckFailures {
                commit: tip.clone(),
                checks,
            },
            deadline,
            train: ctx.config.effective_train().is_some(),
            round: crate::steps::current().and_then(|activity| activity.handle()),
        });
        self.save(ctx);
        let result = self
            .require_search(ctx)
            .and_then(|()| search(self))
            .and_then(|found| self.require_search(ctx).map(|()| found));
        self.search = None;
        self.save(ctx);
        result
    }

    /// Whether a train's culprit search is under way.
    pub(super) fn searching_train(&self) -> bool {
        self.search.as_ref().is_some_and(|s| s.train)
    }

    pub(super) fn train_search_expired(&self, ctx: &Context) -> bool {
        self.search
            .as_ref()
            .is_some_and(|s| s.train && ctx.clock.now() >= s.deadline)
    }

    /// The verb and the supervising loop both enforce a candidate's deadline.
    /// A train owns its cut under a renewable lease. Only its bisection stops
    /// at the deadline so the verb can report the boundaries it confirmed.
    pub(super) fn require_search(&self, ctx: &Context) -> Result<()> {
        require_running()?;
        self.require_train_lease(ctx)?;
        let Some(search) = &self.search else {
            return Ok(());
        };
        if search.train {
            return Ok(());
        }
        if ctx.clock.now() >= search.deadline {
            return Err(Error::Conflict(
                "candidate bisection reached its time limit".into(),
            ));
        }
        if let Ok(staging) = ctx.git.tip(&ctx.config.repository.staging)
            && staging != search.failures.commit
        {
            if let Some(platform) = self.canonical_platform(ctx)
                && let Ok(Some(reply)) = self.poll_candidate(ctx, platform, staging.clone())
                && reply.selected.as_ref() == Some(&search.failures.commit)
                && reply.pending_cut.is_some()
            {
                return Err(Error::Conflict(format!(
                    "an urgent cut is waiting at {staging}"
                )));
            }
            if Self::repairs_cover(ctx, &staging, &search.failures).unwrap_or(false) {
                candidate::advance_to_best_effort(ctx, &staging);
                return Err(Error::Conflict(format!(
                    "all failures have repairs at {staging}"
                )));
            }
        }
        Ok(())
    }
}

impl TipVerifier {
    pub fn verify(&mut self, ctx: &Context, tip: &Commit) -> Result<TipOutcome> {
        self.verify_selected(ctx, &self.select_tip(ctx, tip)?)
    }

    /// Runs the selected tip's checks, then moves master, reports failures or waits.
    pub(super) fn verify_selected(
        &mut self,
        ctx: &Context,
        selected: &Selected,
    ) -> Result<TipOutcome> {
        self.train = None;
        if selected.portable {
            return self.help_train(ctx, selected);
        }
        if selected.held {
            return self.run_held(ctx, selected);
        }
        let started_at = ctx.clock.now();
        let mut tally = meter::Tally::default();
        let outcome = self.run_selected(ctx, selected, &mut tally);
        self.report_round(ctx, selected, started_at, &tally, &outcome);
        self.note_train_spent(ctx, selected, started_at);
        self.note_train_conflict(ctx, selected, &outcome);
        self.note_train_idle(ctx, selected, &tally, &outcome);
        self.list_whole_after(ctx, selected, &outcome);
        outcome
    }

    fn run_selected(
        &mut self,
        ctx: &Context,
        selected: &Selected,
        tally: &mut meter::Tally,
    ) -> Result<TipOutcome> {
        let tip = &selected.commit;
        let failed_descendant = selected.descendant.as_ref();
        self.search = None;
        self.require_machine_on()?;
        if let Some(operation) = &selected.recovery {
            return self.recover_train(ctx, selected, operation);
        }
        // In train mode only a sweep of the deferred checks at `master` has no train pin.
        if selected.pin.is_none() && ctx.config.effective_train().is_some() {
            return self.metered_sweep(ctx, tip, tally);
        }
        self.claim_train(ctx, selected)?;
        self.begin_attempt(ctx, tip)?;
        let last = ctx.git.tip(&ctx.config.repository.master)?;
        if let Some(train) = &self.train {
            train.check_base(&last)?;
        }
        if last != *tip
            && let Some(descendant) = failed_descendant
            && let Some(by) = ancestor::fallback_replacement(ctx, tip, descendant)?
        {
            return Ok(TipOutcome::Superseded { by });
        }
        self.forget_failure_for(tip);
        self.checking = None;
        *self
            .replacement_grace
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.retry_for_stall = None;
        crate::steps::step(format!("verifying tip {tip}"));
        self.master_at_start = Some(last.clone());
        let coverage = ctx.hub.tip_coverage()?;
        let scope = Scope::new(ctx, self, &last, tip, &coverage)?;
        if last == *tip && !scope.catch_up_only() {
            // `master` already holds the tip: another machine verified it, or someone pushed it
            // by hand. The hub records it, so that it and older tips stop showing as waiting.
            let outcome = self.record_verified(
                ctx,
                tip,
                Vec::new(),
                super::promotion::Listings::default(),
                failed_descendant,
            )?;
            if let Some(descendant) = failed_descendant {
                self.finish_fallback(ctx, tip, descendant, None)?;
            }
            self.save(ctx);
            return Ok(outcome);
        }
        // Drops any wait for a tree left over from before the round.
        self.work.take_tree_wait_s();
        let (meter, metered) = meter::Meter::start(ctx, self.clocks.clone());
        let outcome = if self.train.is_some() {
            self.verify_train(&metered, &last, tip, &scope, tally)
        } else {
            self.verify_round(&metered, &last, tip, &scope, tally, failed_descendant)
        };
        self.checking = None;
        *self
            .replacement_grace
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
        self.save(ctx);
        let budgets = self.work.family_budgets();
        meter.waited_for_tree(self.work.take_tree_wait_s());
        let round = meter.finish(ctx, tip, tally, &budgets);
        if let Some(phases) = tally.phases.summary(round.wall_s) {
            eprintln!("ignite: tip {tip} round phases in minutes: {phases}");
        }
        meter::send(ctx, &round);
        let outcome = outcome?;
        if let Some(descendant) = failed_descendant
            && matches!(
                outcome,
                TipOutcome::Verified | TipOutcome::VerifiedWithDeferrals { .. }
            )
        {
            self.finish_fallback(ctx, tip, descendant, None)?;
        }
        Ok(outcome)
    }
}
