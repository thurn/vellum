//! Landing: `ignite land` and `ignite sync` (see "Landing" in `docs/ignite.md`).
//!
//! `ignite land` is the only way commits reach the integration branch. In order:
//!
//! 1. The session must hold the tree's ticket, the tree must be on the ticket's branch, and no
//!    file may be neither committed nor ignored.
//! 2. The branch is rebased onto the remote tip. A conflict exits with code 3 and the files.
//!    On the first pass, the formatters of `[format]` run on the changed files in the ticket
//!    tree, and what they change is committed on the branch (see [`format`]).
//! 3. The gate runs in a landing tree checked out at the rebased commit, or in the ticket tree
//!    when the branch was already at the tip. A landing that changes only Ignite runs the
//!    express commands in the express tree instead (see [`express`]). Every later pass gates in
//!    the tree the first pass chose: a landing tree stays leased to the landing until it ends
//!    and is checked out at each new rebased commit, so it builds only what changed (see
//!    [`passes`]).
//!    When the gate's only faults are checks that fail at the tip too, it runs again with them
//!    known to fail, after the hub has filed their regressions (see [`base`]).
//! 4. The always set and the gate run there, each check from the result cache where it can be.
//!    A pass after one whose gate passed judges again only the families whose inputs the
//!    commits landed since touch, and pushes without running anything when they touch none.
//!    In verdict mode it judges again only the families the exact tip is for (see [`passes`]).
//!    An express pass after one whose commands passed runs them again only when the commits
//!    landed since touch the change's own files or the workspace's build inputs.
//! 5. The hub's lease on the integration branch is taken (180 seconds, renewed while held), only
//!    after the gate has passed. If the tip moved since step 2, the lease is let go and the
//!    landing goes back to step 2. A lease held through a gate once made every other landing
//!    wait for that gate, 15 minutes and more under load, even those that only needed to push.
//!    So only a landing that has lost one or two passes takes it before step 2, and for a
//!    limited time (see [`turn`]).
//!    A landing that conflicts with a protected one waits for that one before it takes the
//!    lease (see [`protection`]).
//!    The lease is renewed once more just before the push; if the hub says another landing
//!    holds it now, the landing starts over. An emergency in force that does not allow the
//!    ticket then refuses the push with exit code 6, keeping the gate's results ([`frozen`]).
//! 6. A record of the landing is written to disk, and the rebased commit is pushed from the
//!    gate's tree. A push the remote refuses because the tip moved deletes the record and goes
//!    back to step 2. A remote that cannot be reached exits with code 4 and keeps the record,
//!    because the push may have landed before the connection failed; the next landing tells
//!    which from whether the record's commit is in the tip's history. A refusal that the tip
//!    moving does not explain (a hook, a protected branch) fails the landing at once, deletes
//!    its record and releases the lease, and a landing gives up after [`MAX_PASSES`] passes.
//!    Records that a landing left `pushing` are settled by the daemon's sender (see
//!    [`resolve`]).
//! 7. The hub is told what landed, which closes the ticket and switches on the ticket's own
//!    switched-off checks that the gate passed (see [`crate::claim::off_checks`]). If it cannot
//!    be reached, the record stays on disk and the ticket closes when the hub returns (see
//!    [`records`]). The ticket tree is released and its saved branch, if any, is deleted.
//! 8. If the release branch is configured and the landed commits changed Ignite's own source,
//!    the commit also moves the release branch, if the release family's checks passed. That
//!    was decided after step 4 and before the lease, running the family there if the gate did
//!    not run all of it, so only a push is left here (see [`release`]). It never fails.
//!
//! `ignite sync` does step 1's checks and step 2 alone. With `[land] mode = "verdict"`, a change
//! that touches none of Ignite's own source lands by [`by_verdict`] instead.
//!
//! Each step is recorded as it starts (see [`crate::steps`]), so `ignite wait`, `ignite status`
//! and the client of `ignite land` can say what the landing is doing. `ignite stop` ends a
//! landing up to the moment its push begins, and is refused while the push runs and after it
//! succeeds. A push the remote rejects lets the landing be stopped again.

mod args;
pub(crate) mod attribution;
mod base;
pub mod both_sides;
mod bundle;
pub(crate) mod by_verdict;
mod comparison;
pub mod env;
mod evidence;
pub mod express;
mod express_tip;
pub mod format;
mod frozen;
pub(crate) mod kept_tree;
pub(crate) mod lease;
mod lint_names;
mod message;
mod moving;
mod older_base;
pub(crate) mod passes;
mod possibly_fixed;
mod progress;
mod protection;
pub(crate) mod publish;
mod recheck_first;
pub mod records;
mod recovery;
mod release;
mod replies;
mod resolve;
mod retire_only;
mod set_aside;
mod settle;
mod stack;
mod staging_tip;
pub mod stale;
mod timeline;
mod toolchain;
mod train;
mod tree;
mod turn;
pub(crate) mod turn_cores;
mod unanswered;
mod undone;
mod verification;
mod watch;

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::fakes::TestTrees;

use ignite_core::protocol::hub::RunStage;
use std::sync::Arc;

use ignite_core::ids::Commit;
use ignite_core::protocol::Class;
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::protocol::hub::{Landed, Reservation};
use ignite_core::protocol::tickets::LandedWork;
use ignite_core::traits::{Error, Push, Rebase};

use self::turn::AtLimit;
use crate::checks::verbs::render;
use crate::checks::{GateRun, RunOptions};
use crate::server::{Context, Verb, error_reply};
use crate::steps;
use crate::update::prebuild;
use args::LandArgs;
use env::{GateTree, LandGate, LandTrees, TicketTree};
use express::{ExpressLane, Expressed};
use format::{Formatted, Formatter};
use passes::{GateHome, Passed};
use progress::SavedGate;
use records::{LandingRecord, RecordState, Records};
use replies::{Settled, Summary, conflict, failed_gate, gave_up, nothing_to_land, stopped};
use set_aside::{Judged, SetAside};
use staging_tip::Stage;
use timeline::{Mode, Timeline};

/// The passes after which a landing gives up, so a branch that never gets a push through
/// (the tip keeps moving, or the remote keeps answering that it moved) ends with a message.
const MAX_PASSES: u32 = 10;

/// The landing machinery that `ignite land` and `ignite sync` share.
pub struct Landing {
    pub trees: Arc<dyn LandTrees>,
    pub gate: Arc<dyn LandGate>,
    pub records: Records,
    /// The machine's express lane; `None` sends every landing through the gate.
    pub express: Option<Arc<dyn ExpressLane>>,
    /// The repository's formatters; `None` formats nothing.
    pub format: Option<Arc<dyn Formatter>>,
    /// Waits this many seconds before trying a busy lease again: a sleep in the daemon, a move
    /// of the fake clock in tests.
    pub pause: Arc<dyn Fn(f64) + Send + Sync>,
    /// The daemon's database, where it keeps the emergency it last heard (see [`frozen`]) and
    /// the checks each ticket's last refused gate failed (see [`recheck_first`]).
    pub emergency_db: Option<Arc<std::sync::Mutex<rusqlite::Connection>>>,
}

/// `ignite land [-m "<note>"] [--fresh]`: rebases, runs the gate and lands the commits. Without
/// a note, the landed commits' subjects, one per line, are the note.
pub struct LandVerb {
    pub landing: Arc<Landing>,
}

impl Verb for LandVerb {
    fn name(&self) -> &'static str {
        "land"
    }

    /// A landing rebases, builds and pushes its tree, so nothing else may change the tree
    /// while it runs, and a second landing of it is refused.
    fn holds_the_tree(&self) -> bool {
        true
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        let Some(args) = LandArgs::parse(&req.args) else {
            return Reply::text(Exit::Usage, LandArgs::USAGE);
        };
        self.landing.land(ctx, req, &args)
    }
}

/// `ignite sync [--rebase]`: rebases the tree's branch onto the tip, or keeps its base (see
/// [`Landing::kept_base`]).
pub struct SyncVerb {
    pub landing: Arc<Landing>,
}

impl Verb for SyncVerb {
    fn holds_the_tree(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "sync"
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        let rebase = match req.args.as_slice() {
            [] => false,
            [flag] if flag == "--rebase" => true,
            _ => return Reply::text(Exit::Usage, "usage: ignite sync [--rebase]"),
        };
        self.landing.sync(ctx, req.pid, rebase)
    }
}

/// A reply that ends the verb early.
type Stop = Box<Reply>;

#[allow(clippy::unnecessary_box_returns)]
fn stop(exit: Exit, lines: &[(String, String)]) -> Stop {
    Box::new(Reply::text(exit, render(lines)))
}

fn line(label: &str, value: impl Into<String>) -> (String, String) {
    (label.to_owned(), value.into())
}

fn short(commit: &Commit) -> &str {
    let text = commit.as_str();
    &text[..text.len().min(7)]
}

impl Landing {
    /// Settles and resends pending landings. The daemon's sender also offers their successors.
    pub fn deliver_pending(
        &self,
        ctx: &Context,
        handoff: impl FnMut(&Landed, &Reservation),
        pressure: impl FnMut()
            -> Result<Option<ignite_core::dispatch_pressure::DispatchPressure>, Error>,
    ) {
        self.resolve_pushing(ctx);
        if let Err(error) = self
            .records
            .deliver_all(ctx.hub.as_ref(), handoff, pressure)
        {
            eprintln!("ignite: landings not recorded at the hub: {error}");
        }
    }

    /// The whole landing. `Err` is any reply but a landing.
    fn land_checked(&self, ctx: &Context, req: &Request, args: &LandArgs) -> Result<Reply, Stop> {
        self.land_at(ctx, req, args, &self.held_tree(ctx, true)?)
    }

    #[allow(clippy::too_many_lines)]
    fn land_at(
        &self,
        ctx: &Context,
        req: &Request,
        args: &LandArgs,
        held: &TicketTree,
    ) -> Result<Reply, Stop> {
        let isolated = ctx.tree.as_ref() != Some(&held.tree);
        let mut held_checks = None;
        let ticket = held.ticket.clone();
        let session = held.session.clone().ok_or_else(|| {
            stop(
                Exit::Conflict,
                &[line("conflict", "no session holds the ticket")],
            )
        })?;
        let staging = ctx.config.repository.staging.clone();
        let holder = format!("{}:{ticket}", ctx.machine);
        let io = |e: Error| Box::new(error_reply(&e));
        // What the landing builds and runs is `land` work for its ticket (see `crate::steps`).
        steps::set_class(Class::Land);
        steps::set_ticket(&ticket, Some(&session));

        // A landing already pushed but not yet told to the hub is never pushed again.
        let mut interrupted = None;
        match self.records.get(&ticket).map_err(io)? {
            Some(record) if record.state == RecordState::Pushed => {
                return Ok(self.finish(ctx, req, held, &record));
            }
            Some(record) => interrupted = Some(record),
            None => {}
        }

        let from_tree = || crate::emergency::ignite_only_tree(ctx, &held.path);
        self.refuse_if_frozen(ctx, held, &session, &ticket, false, &from_tree)?;
        let repairs = recovery::checked_repairs(ctx, &ticket)?;
        let mut turns = self.turns_of(ctx, &ticket);
        let mut protection = self.protection(ctx, &ticket);
        let mut home = GateHome::new(self.trees.clone(), held);
        let mut last_passed: Option<Passed> = None;
        let mut oldest_base: Option<Commit> = None;
        let mut last_expressed: Option<Expressed> = None;
        let mut passes = 0;
        let mut last_cause = String::new();
        let mut first_landed_since = None;
        let mut formatted: Option<Formatted> = None;
        // Lints are fixed by machine once a landing.
        let mut fixed_lints = false;
        // Checks found failing at the tip as well, left out of every later gate (see `base`).
        let mut excused = crate::checks::Excused::new();
        let doubted = possibly_fixed::Doubted::default();
        let gate_history = std::sync::Arc::new(crate::checks::GateHistory::default());
        self.gate.share_history(&ticket, &gate_history);
        let mut timeline = Timeline::start(
            ctx,
            self.gate.as_ref(),
            &self.records,
            &ticket,
            Mode::ExactTip,
        );
        loop {
            timeline.next_pass(ctx, &last_cause);
            if turns.counted(passes) >= MAX_PASSES {
                return Err(gave_up(&[
                    line(
                        "failed",
                        format!(
                            "gave up after {MAX_PASSES} passes: {staging} moved or refused the \
                                 push every time (last: {last_cause})"
                        ),
                    ),
                    line("next", "wait a minute, then run ignite land again"),
                ]));
            }
            // A pass that must run the whole gate would hold the lease too long for a turn.
            let limit = match (&last_passed, self.exact_tip_families(ctx)) {
                (Some(last), Some(_)) if last.whole() => turns.limit(),
                // The whole gate ran in time in this ticket's last `ignite land`.
                (None, Some(_)) if turns.waited_before() => turns.limit(),
                _ => turn::Limit::WholeGate,
            };
            // Not before an interrupted push is looked for: it may already have landed.
            if interrupted.is_none() {
                Self::refuse_if_policy_changed(ctx)?;
            }
            self.begin_pass(ctx, &holder, &ticket, &mut turns, &mut timeline, limit)
                .map_err(io)?;
            let tip = Self::staging_tip(ctx, Stage::BeforeChecks)?;
            if let Some(mut record) = interrupted.take() {
                // A push that the daemon began before it stopped landed only if its commit is
                // in the tip's history. An empty rebase does not show that: it is as empty when
                // the ticket's changes reached the branch some other way and the push never did.
                if self
                    .trees
                    .is_ancestor(&held.path, &record.commit, &tip)
                    .map_err(io)?
                {
                    record.state = RecordState::Pushed;
                    self.records.write(&record).map_err(io)?;
                    return Ok(self.finish(ctx, req, held, &record));
                }
                // The interrupted push never landed: start again from nothing.
                self.records.remove(&record.landed.ticket).map_err(io)?;
            }
            let off = match &mut held_checks {
                Some(checks) => checks,
                None => held_checks.insert(Self::off_checks(ctx, &ticket, args)?),
            };
            Self::refuse_if_policy_changed(ctx)?;
            steps::step(format!("rebasing onto {staging} {}", short(&tip)));
            let rebased = Self::rebase_onto_newest(ctx, held, &tip)?;
            let tip = rebased.onto.clone();
            let (tip, mut rebased) = if passes > 0 {
                let on_tip = (tip, rebased);
                let who = (&*holder, &ticket);
                let (turns, timeline) = (&mut turns, &mut timeline);
                self.past_protected(ctx, who, &held.path, on_tip, turns, timeline, |tip| {
                    let rebased = Self::rebase_onto_newest(ctx, held, tip)?;
                    if rebased.head != rebased.onto {
                        protection.cover(&held.path, &rebased.head);
                    }
                    Ok(rebased)
                })?
            } else {
                (tip, rebased)
            };
            first_landed_since.get_or_insert(rebased.landed_since);
            if rebased.head == rebased.onto {
                return self.settle_without_commits(ctx, args, held, off);
            }
            passes += 1;
            undone::refuse(ctx, &rebased.onto, &rebased.head)?;
            let mut changed = ctx.git.changed(&rebased.onto, &rebased.head).map_err(io)?;
            if formatted.is_none() {
                formatted = self.format_changes(ctx, held, &mut rebased, &mut changed)?;
            }
            protection.cover(&held.path, &rebased.head);
            let format_onto = |reply: Reply| match &formatted {
                Some(done) => Box::new(done.onto(reply)),
                None => Box::new(reply),
            };
            let set_aside = !turns.fails_on_staging.is_empty();
            let express = if off.any() || !repairs.is_empty() || set_aside {
                None
            } else {
                self.express_for(ctx, &held.path, &changed)
            };
            if express.is_none() {
                moving::refuse_if_moved(ctx, &session, &ticket, &changed)?;
            }
            prebuild::offer(ctx, &held.path, &rebased.head, express.is_some());
            // An express landing runs its commands in its own ticket tree, which the rebase has
            // put at the rebased commit, so express landings run side by side. They once all ran
            // in one shared tree under one lock, and on 2026-11-18 eight of them queued behind
            // each other for up to 32 minutes: each one that lost the race for the tip while it
            // waited ran its commands again.
            let gate_tree = match (isolated, &express) {
                (true, _) | (_, Some(_)) => GateTree {
                    tree: held.tree.clone(),
                    path: held.path.clone(),
                },
                (false, None) => home
                    .for_pass(&holder, &rebased, held, &changed)
                    .map_err(io)?,
            };
            let options = RunOptions {
                verb: "land".to_owned(),
                class: Class::Land,
                stage: RunStage::Gate,
                rerun: false,
                ticket: Some(ticket.clone()),
                session: Some(session.clone()),
                reserve: None,
            };
            // An earlier run of this landing that was cut off may have passed this very gate.
            let saved = match express {
                None if !set_aside => timeline.saved_gate(ctx, &rebased, off),
                _ => None,
            };
            let resumed = saved.is_some();
            let (gated, expressed) = if let Some(saved) = saved {
                excused = saved.excused;
                (saved.gated, None)
            } else if let Some((lane, section)) = &express {
                // A pass after one whose commands passed, or after `ignite check` passed them in
                // this tree, runs them again only when the commits landed since touch what they
                // depend on (see `express::Expressed` and `express::reused`).
                let carried = match &last_expressed {
                    Some(earlier) => {
                        earlier.carried(ctx.git.as_ref(), section, &rebased.head, &changed)
                    }
                    None => express::reused(
                        *lane,
                        ctx.git.as_ref(),
                        section,
                        &held.path,
                        &rebased.head,
                        &changed,
                    ),
                };
                let run = carried
                    .map_err(io)?
                    .unwrap_or_else(|| lane.run_in(&held.path, section, &changed));
                (GateRun::default(), Some(run))
            } else {
                let aside = SetAside::default();
                let mut pass = base::Pass {
                    repair: None,
                    holder: &holder,
                    tree: &gate_tree,
                    borrowable: gate_tree.tree != held.tree,
                    rebased: &rebased,
                    options: &options,
                    carried: None,
                    earlier: None,
                    onto_tip: true,
                    replays: false,
                    own: off.open(),
                    turns: None,
                    set_aside: Some(&aside),
                    doubted: &doubted,
                    history: &gate_history,
                };
                // The checks that the last pass could not file run first, while the tip is new.
                if set_aside {
                    let restore = off.checks_to_restore();
                    let judge = || self.judge_set_aside(ctx, &pass, &turns, &restore);
                    let Some((judged, seconds)) = turns.limited(ctx, AtLimit::Stops, judge)? else {
                        last_cause = turns.over_limit("checks");
                        continue;
                    };
                    turns.note_on_staging(seconds);
                    let keys = std::mem::take(&mut turns.fails_on_staging);
                    match judged {
                        Judged::Settled(settled) => {
                            settled.apply(&keys, &mut excused, &mut last_passed);
                        }
                        Judged::Moved => {
                            last_cause = set_aside::cause(&keys);
                            turns.fails_on_staging = keys;
                            continue;
                        }
                        Judged::Refused(gated) => {
                            let failed =
                                failed_gate(&staging, &rebased, &gated, &gate_tree.path, false);
                            return Err(format_onto(timeline.onto(
                                ctx.clock.now(),
                                failed,
                                gated.seconds,
                            )));
                        }
                    }
                }
                // A pass after one whose gate passed (or a retry after a refused gate)
                // judges again only what the commits landed since or the fix can change.
                let reworked = (last_passed.is_none() && !off.any() && !off.has_regressions())
                    .then(|| self.reworked_exact_tip(ctx, &ticket, &held.path, &rebased, &changed))
                    .flatten();
                oldest_base = reworked.as_ref().map(|r| r.since.clone()).or(oldest_base);
                let carried = match (&reworked, &last_passed) {
                    (Some(reworked), _) => Some(reworked.carried.clone()),
                    (None, Some(earlier)) => earlier
                        .carried(ctx, &rebased.head, &changed, self.exact_tip_families(ctx))
                        .map_err(io)?,
                    (None, None) => None,
                };
                // The rebase changed the change's own files, so the whole gate runs.
                if carried.is_none() && last_passed.is_some() {
                    turns.end();
                }
                steps::step(format!("running the gate in {}", gate_tree.tree));
                pass.carried = carried.as_ref();
                pass.earlier = reworked
                    .as_ref()
                    .map(|r| &r.passed)
                    .or(last_passed.as_ref());
                pass.turns = Some(&turns);
                let source = watch::Replay::new(&held.path, &rebased.head);
                // A tip that moves to a copy of the change, or to a change it conflicts with,
                // ends the gate at once (see `watch`), and the checks run before it too.
                let gate = || {
                    timeline.start_gate(ctx, &self.records);
                    let gated = watch::unless_settled(
                        ctx,
                        &source,
                        &tip,
                        &|| {
                            self.frozen_mid_gate(ctx, held, &session, &ticket, &|| {
                                crate::emergency::ignite_only(ctx, &held.path, &changed)
                            })
                        },
                        || {
                            // Previously failed checks can refuse the landing before the gate.
                            let (commit, tree) = (&rebased.head, &gate_tree);
                            self.recheck_first(ctx, tree, commit, &options, &excused)
                                .map_or_else(|| self.gate_pass(ctx, &pass, &mut excused, None), Ok)
                        },
                    )
                    .or_else(|(settled, ended)| {
                        let since = oldest_base.clone();
                        self.note_checked_end(ctx, &ticket, &held.path, &rebased, &ended, since);
                        self.ended_gate(ctx, &source, settled, ended)
                    })?;
                    if steps::stop_requested() {
                        return Err(stopped());
                    }
                    Ok(gated)
                };
                let gated = match turns.limited(ctx, AtLimit::Stops, gate)? {
                    None => {
                        // What it set aside is still left out, so the next pass must judge it.
                        aside.end_pass(&mut turns);
                        last_cause = turns.over_limit("checks");
                        continue;
                    }
                    Some(Ok(gated)) => gated,
                    Some(Err(moved)) => {
                        last_cause =
                            format!("{staging} moved to {} {}", short(&moved.tip), moved.cause);
                        last_passed = base::partial_passed(&rebased.head, &changed, *moved.partial)
                            .or(last_passed);
                        excused.clear();
                        continue;
                    }
                };
                // `staging` moved before the checks set aside could be filed, so this pass cannot
                // land, and nothing is pushed before the next one has judged them.
                if gated.run.passed()
                    && let Some(cause) = aside.end_pass(&mut turns)
                {
                    last_cause = cause;
                    last_passed = Some(Passed::new(rebased.head.clone(), changed, gated));
                    continue;
                }
                (gated, None)
            };
            // The landing tree, if the landing holds one, stays leased while the landing goes
            // back to rebase, and is freed when `home` is dropped as the landing ends.
            if steps::stop_requested() {
                return Err(stopped());
            }
            if let (Some(run), Some((_, section))) = (&expressed, &express)
                && !run.passed()
            {
                let refused = self.refused_express(ctx, &rebased, section, run, &options);
                return Err(format_onto(refused));
            }
            // A saved gate has already updated the claim history and recorded its verdict.
            if !resumed {
                self.observe_gate(&options, &gated, &excused);
            }
            let gated_head = rebased.head.clone();
            if !fixed_lints
                && !resumed
                && expressed.is_none()
                && let Some(commit) =
                    self.fix_lints(ctx, held, &mut rebased, &mut changed, &gated)?
            {
                fixed_lints = true;
                formatted.get_or_insert_default().fixed = Some(commit);
                last_cause = "the lints the checks reported were fixed".to_owned();
                // The next pass runs only the checks whose inputs the fix changed, and the
                // ones that failed.
                last_passed = base::partial_passed(&gated_head, &changed, gated).or(last_passed);
                continue;
            }
            if !resumed && expressed.is_none() {
                let failed = self.gate_refusal(ctx, &ticket, &rebased, &gated, &gate_tree.path);
                self.note_checked_gate(
                    ctx,
                    &ticket,
                    &held.path,
                    &rebased,
                    (&gated, failed.is_none()),
                    oldest_base.clone(),
                );
                if let Some(failed) = failed {
                    let failed = timeline.onto(ctx.clock.now(), failed, gated.seconds);
                    return Err(format_onto(failed));
                }
                let saved = SavedGate::new(ctx, &rebased, off, &gated, &excused, None);
                self.records.save_gate(&ticket, saved);
            }
            off.note(&gated.run);
            off.note_known(&gated, &ticket);
            // Whether the commit may move the release branch is settled now, running the
            // release family if the gate did not, so nothing but a push is left after the
            // landing's own push (see `release`).
            let mut gated = gated;
            let judged = turns.limited(ctx, AtLimit::Stops, || {
                self.require_repairs(ctx, &gate_tree, &options, &repairs, &gated)?;
                let history = expressed.is_none().then_some(&gate_history);
                let verdict =
                    self.judge_release(ctx, &gate_tree, &changed, &mut gated, &options, history);
                if steps::stop_requested() {
                    return Err(stopped());
                }
                Ok(verdict)
            })?;
            let Some(verdict) = judged else {
                last_cause = turns.over_limit("checks");
                continue;
            };
            timeline.checked(&gated.run);
            let (commit, files) = (rebased.head.clone(), changed.clone());
            if let (Some(run), Some((_, section))) = (&expressed, express) {
                last_expressed = Some(Expressed::new(commit, files, section, run.clone()));
            } else {
                if let Some(families) = self.exact_tip_families(ctx).filter(|_| !resumed) {
                    turns.measure(ctx, &gated, &families);
                }
                last_passed = Some(Passed::new(commit, files, gated.clone()));
            }

            // A lease that expired while the gate ran, or that another landing took over, is not
            // this landing's any more: pushing now could race the new holder.
            let commit = (&*held.path, &rebased.head, &tip);
            let lease = match self
                .push_lease(ctx, &holder, &ticket, commit, &mut turns)
                .map_err(io)?
            {
                Ok(lease) => lease,
                Err(lost) => {
                    last_cause = lost;
                    continue;
                }
            };
            let now = Self::staging_tip(ctx, Stage::BeforePush)?;
            if now != tip {
                last_cause = lease.tip_moved(&tip, &now);
                continue;
            }
            let ignite_only = || crate::emergency::ignite_only(ctx, &held.path, &changed);
            let heard = self.refuse_if_frozen(ctx, held, &session, &ticket, true, &ignite_only)?;
            Self::check_scope(ctx, &ticket, &changed, Some(&lease))?;

            let note = match &args.note {
                Some(note) => note.clone(),
                None => self
                    .trees
                    .subjects(&held.path, &rebased.onto, &rebased.head)
                    .map_err(io)?
                    .join("\n"),
            };
            let mut work = LandedWork {
                bundle: Vec::new(),
                commits: self
                    .trees
                    .commits(&held.path, &rebased.onto, &rebased.head)
                    .map_err(io)?,
                files: changed.clone(),
                note: note.clone(),
                gated_base: None,
                repair_passes: off.repair_passes(&gated.run),
                // The gate ran on the pushed commit itself.
                replay_passes: Vec::new(),
                displaced_catches: gated.displaced_catches.clone(),
                emergency_heard: Some(heard),
            };
            self.bundle(ctx, held, &rebased.onto, &rebased.head, &mut work)?;
            self.list_retired(ctx, held, off, &options);
            let settled = off.settle(&ticket)?;
            let mut landed = message::landed_message(
                ctx,
                ticket.clone(),
                session.clone(),
                &rebased.onto,
                &rebased.head,
                work,
                args.fresh,
                settled.switch_on,
                settled.retire,
                settled.still_failing,
                self.gate.gate_history(&options, &[], &[]),
            );
            // The hub queues a commit that passed the release family for a fleet machine to
            // publish, in case this landing's own push to the release ref is refused (see
            // `release`).
            landed.release = matches!(verdict, Some(Ok(()))).then(|| rebased.head.clone());
            let mut record = LandingRecord {
                landed,
                commit: rebased.head.clone(),
                state: RecordState::Pushing,
                written_at: Some(ctx.clock.now()),
                tree: (!isolated).then(|| held.tree.clone()),
            };
            // A push cut short may or may not have reached the remote, so from here on the
            // landing refuses `ignite stop`, `ignite close` and `ignite release`.
            if !record.begin_push(&staging) {
                return Err(stopped());
            }
            // The daemon does not restart into a new build from the record's write until the
            // push has been recorded either way.
            let critical = steps::critical();
            self.records.write(&record).map_err(io)?;
            steps::step(format!("pushing {} to {staging}", short(&rebased.head)));
            let pushed = self.push_once(ctx, &gate_tree.path, &rebased.head);
            match pushed {
                Ok(Push::Pushed { .. }) => {
                    record.pushed(ctx.clock.now());
                    self.records.write(&record).map_err(io)?;
                    drop(critical);
                }
                // Nothing was pushed, so the landing may be stopped again while it goes back
                // to rebase.
                Ok(Push::Rejected { reason }) => {
                    steps::allow_stop();
                    last_cause = reason;
                    self.records
                        .remove_if(&ticket, &record.commit)
                        .map_err(io)?;
                    continue;
                }
                // The remote answered that it refuses the commit (a hook, a protected branch, a
                // file over its size limit), so nothing was pushed and the record is dropped.
                // The lease is released as the error returns.
                Err(error @ Error::Conflict(_)) => {
                    self.records
                        .remove_if(&ticket, &record.commit)
                        .map_err(io)?;
                    return Err(io(error));
                }
                // The push may still have reached the remote, so the record stays `pushing`: the
                // next landing, or the daemon's sender, looks for the commit on the branch.
                Err(error) => return Err(unanswered::push(ctx, &rebased.head, &error)),
            }
            drop(lease);
            // The ticket closes and its tree is freed before the release branch moves, which
            // needs neither.
            let settled = self.settle(ctx, req, held, &record);
            let release = self.move_release(ctx, &gate_tree, &rebased.head, verdict);
            home.release(Some(&rebased.head));
            let summary = Summary {
                tip,
                landed_since: first_landed_since.unwrap_or(0),
                passes,
                gated,
                release,
                express: expressed,
                formatted,
                timeline,
            };
            return Ok(Self::reply(
                ctx,
                &record,
                settled,
                Some(&summary),
                Some(&note),
            ));
        }
    }

    /// Step 7 for a landing pushed earlier, which has nothing else to report.
    fn finish(
        &self,
        ctx: &Context,
        req: &Request,
        held: &TicketTree,
        record: &LandingRecord,
    ) -> Reply {
        let settled = self.settle(ctx, req, held, record);
        Self::reply(ctx, record, settled, None, None)
    }

    /// Step 7: tells the hub, releases the ticket tree and deletes the saved branch.
    fn settle(
        &self,
        ctx: &Context,
        req: &Request,
        held: &TicketTree,
        rec: &LandingRecord,
    ) -> Settled {
        self.settle_parked(ctx, req, held, rec, &rec.commit)
    }
}

/// A clean rebase.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Rebased {
    onto: Commit,
    head: Commit,
    landed_since: u32,
}
