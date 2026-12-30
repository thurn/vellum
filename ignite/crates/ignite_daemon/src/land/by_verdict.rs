//! Landing by verdict: `[land] mode = "verdict"` (see "Landing by verdict" in `docs/ignite.md`).
//!
//! A verdict (see [`crate::verdicts`]) records that the gate passed for one exact tree of files
//! on one base commit. A landing in this mode:
//!
//! 1. Checks the ticket tree as [`Landing::land_checked`] does, settles a record that an earlier
//!    landing left, and runs the formatters on the change.
//! 2. Takes the merge base of the tree's `HEAD` with the tip. A base committed longer than
//!    `max_base_age_hours` ago is replaced: the ticket tree is rebased onto the tip for real,
//!    unless `keep_aged_base_with_verdict` is set and a fresh verdict exists for that base.
//! 3. Looks up the verdict for the tree, the base and the `[gate]` section. Without one, it
//!    checks that the change can replay onto the current tip, then runs the gate in the ticket
//!    tree as it is, comparing a failure with the base (see [`super::base`]). It stores the verdict
//!    when the gate passes. When `staging` comes to hold the whole change while the gate runs,
//!    the gate ends and the landing answers that there is nothing to land (see [`super::watch`]). If
//!    every failure also occurs at a base older than the tip, or a check is incomplete there, the
//!    gate runs again without those checks, and step 4 runs them on the replayed commit.
//!    A ticket that holds checks the hub has switched off skips the lookup, so its gate runs
//!    them (see [`crate::claim::off_checks`]), and step 4 runs them again on the replayed commit
//!    ([`held`]).
//! 4. Uses the earlier replay if the tip and ticket head still match, otherwise rebases the
//!    change onto the tip in git's object database ([`Git::replay`]). If the ticket
//!    and the commits since its gated base change a common path, runs `recheck_on_overlap` on
//!    the replayed commit. With `recheck_builds`, a replay onto any commit but the gated base
//!    also runs the families declared `builds = true` that the gate judged, so a change that
//!    compiles alone but not with the commits landed since is refused (see [`recheck`]). Then
//!    takes the lease and pushes. When the tip moves or the remote
//!    rejects the push, it starts again with the new tip. After two such passes, or one
//!    whose recheck was short, it takes the lease before it replays, and holds it through the
//!    recheck (see [`turn`]). A conflict exits
//!    with code 3.
//! 5. Tells the hub and releases the ticket tree parked at its own `HEAD`, which is what its
//!    builds match: the pushed commit exists only in the object database.
//!
//! A ticket that a tip round reverted (metadata `reverted` at the hub) skips steps 2 and 3: its
//! ticket tree is rebased onto the tip for real and the gate runs there, so the build checks,
//! which are in the always set, judge the rebased code.
//!
//! A change to Ignite's own source never lands here, in either mode: [`Landing::land_checked`]
//! compiles and tests it on the exact commit that lands and moves the release branch to that
//! commit, and a replayed commit that nothing compiled could move it to a release that no daemon
//! can build. Every change the express lane takes goes there too. A change that mixes Ignite's
//! source with files outside the `[express] paths` is refused, by `ignite land` and by
//! `ignite check` ([`refuse_mixed`]), so that every change to Ignite stays an express landing.

use std::collections::HashSet;

use serde_json::json;

use ignite_core::config::LandMode;
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Class;
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::protocol::hub::{RunStage, VerdictKey, verdict_settings};
use ignite_core::protocol::tickets::LandedWork;
use ignite_core::traits::{Error, Push};

use super::args::LandArgs;
use super::base::{MovedTip, partial_passed, without_failed_families};
use super::env::{GateTree, TicketTree};
use super::passes::Passed;
use super::possibly_fixed::Doubted;
use super::progress::SavedGate;
use super::records::{LandingRecord, RecordState};
use super::replies::{gave_up, nothing_to_land, stopped};
use super::staging_tip::Stage;
use super::timeline::{Mode, Timeline};
use super::{Landing, Rebased, Stop, line, older_base, short, stop, turn};
use crate::checks::verbs::render;
use crate::checks::{Excused, GateRun, RunOptions};
use crate::server::{Context, error_reply};
use crate::steps;

mod cleared;
mod held;
pub(super) mod in_tree;
mod lines;
mod mixed;
mod on_staging;
mod planned;
mod rebased;
pub(super) mod recheck;

use lines::judged_lines;
pub(crate) use mixed::refuse_mixed;
use mixed::touches_ignite;
use planned::replay_candidate;

/// The times a landing by verdict rebases and runs its whole gate again, because its failures
/// fail at an older base too or `staging` moved while they were compared, before it gives up.
/// Each such pass runs the whole gate, which took 40 to 70 minutes in a cloud container, so
/// 20 of them once let a landing run for 6 hours without landing.
const MAX_GATE_REBASES: u32 = 6;

/// Where the change stands before the landing touches anything: the tip, the tree's `HEAD`,
/// their merge base and the files the change touches since it.
struct Start {
    tip: Commit,
    head: Commit,
    base: Commit,
    changed: Vec<String>,
}

/// How the gate was settled before the push, for the reply.
pub(super) enum Judged {
    /// A stored verdict: how long ago it passed, in seconds, and the families its gate judged.
    Reused {
        age_s: f64,
        /// The base the verdict was earned on, when the ticket was rebased since without
        /// changing the change (see [`rebased`]); `None` when it is the branch's base now.
        on: Option<Commit>,
        families: Vec<String>,
        deferred_builds: Vec<String>,
        displaced_catches: Vec<CheckName>,
    },
    /// The gate ran in the ticket tree; the `verdict` line says whether it was stored.
    Ran { gated: Box<GateRun>, stored: String },
}

impl Landing {
    /// The whole landing in the configured mode: [`Landing::land_checked`] in strict mode, and
    /// in verdict mode for a change to Ignite's own source or one the express lane takes;
    /// [`Landing::land_by_verdict`] for any other change in verdict mode.
    pub(super) fn land_in_mode(
        &self,
        ctx: &Context,
        req: &Request,
        args: &LandArgs,
    ) -> Result<Reply, Stop> {
        if ctx.config.land.mode == LandMode::Strict {
            return self.land_checked(ctx, req, args);
        }
        let held = self.held_tree(ctx, true)?;
        let io = |e: Error| Box::new(error_reply(&e));
        let tip = Self::staging_tip(ctx, Stage::BeforeChecks)?;
        let branch_head = self.trees.head(&held.path).map_err(io)?;
        let base = ctx
            .git
            .merge_base(&held.path, &branch_head, &tip)
            .map_err(io)?;
        let changed = ctx.git.changed(&base, &branch_head).map_err(io)?;
        if let Some(refused) = refuse_mixed(ctx, &held.path, || Ok(changed.clone())) {
            return Err(Box::new(refused));
        }
        if touches_ignite(ctx, &changed) || self.express_for(ctx, &held.path, &changed).is_some() {
            return self.land_checked(ctx, req, args);
        }
        let start = Start {
            tip,
            head: branch_head,
            base,
            changed,
        };
        self.land_by_verdict(ctx, req, args, &held, start)
    }

    /// The landing by verdict that the module's header describes. `Err` is any reply but a
    /// landing.
    #[allow(clippy::too_many_lines)]
    fn land_by_verdict(
        &self,
        ctx: &Context,
        req: &Request,
        args: &LandArgs,
        held: &TicketTree,
        start: Start,
    ) -> Result<Reply, Stop> {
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
        steps::set_class(Class::Land);
        steps::set_ticket(&ticket, Some(&session));

        // A landing already pushed but not yet told to the hub is never pushed again, and one
        // whose push was cut short landed only if its commit is in the tip's history.
        match self.records.get(&ticket).map_err(io)? {
            Some(record) if record.state == RecordState::Pushed => {
                return Ok(self.finish_parked(ctx, req, held, &record, &start.head));
            }
            Some(mut record) => {
                if self
                    .trees
                    .is_ancestor(&held.path, &record.commit, &start.tip)
                    .map_err(io)?
                {
                    record.state = RecordState::Pushed;
                    self.records.write(&record).map_err(io)?;
                    return Ok(self.finish_parked(ctx, req, held, &record, &start.head));
                }
                self.records.remove(&ticket).map_err(io)?;
            }
            None => {}
        }
        let mut off = Self::off_checks(ctx, &ticket, args)?;
        if start.changed.is_empty() {
            return self.settle_without_commits(ctx, args, held, &mut off);
        }
        let gate = self.gate.as_ref();
        let mut timeline = Timeline::start(ctx, gate, &self.records, &ticket, Mode::ByVerdict);
        // Landing by verdict asks about an emergency at its start and its push as a checked
        // landing does. Before it did, a cloud session, whose daemon hears no heartbeat, landed
        // three tickets by verdict through a landings-only emergency. `land_in_mode` sends every
        // change to Ignite's source to the checked landing, so this one is never Ignite-only.
        self.refuse_if_frozen(ctx, held, &session, &ticket, false, &|| false)?;

        let Start {
            mut tip,
            head,
            base,
            mut changed,
        } = start;
        // The commit the ticket tree's build is taken to match: the session built its own edits
        // there, and each gate pass builds the commit it judges.
        let mut built = head.clone();
        let mut at = Rebased {
            onto: base,
            head,
            landed_since: 0,
        };
        let mut formatted = self.format_changes(ctx, held, &mut at, &mut changed)?;
        // Lints are fixed by machine once a landing.
        let mut fixed_lints = false;
        let (reverted, repairs) = super::recovery::repairs(ctx, &ticket)?;
        let committed = ctx.git.committed_at(&held.path, &at.onto).map_err(io)?;
        let age_h = ctx.clock.now().seconds_since(committed) / 3600.0;
        // `keep_aged_base_with_verdict`: a base only too old, whose tree already holds a fresh
        // verdict, would be rebased and rebuilt at a new commit just to be gated again, when
        // the verdict lets the landing proceed without a gate.
        let keeps_base = !reverted
            && ctx.config.land.keep_aged_base_with_verdict
            && !off.any()
            && !off.has_regressions()
            && {
                let key = VerdictKey {
                    tree: ctx.git.tree_id(&held.path).map_err(io)?,
                    base: at.onto.clone(),
                    settings: verdict_settings(&ctx.config),
                };
                self.gate
                    .verdict(ctx, &key)
                    .is_some_and(|v| crate::verdicts::fresh(ctx, &v))
            };
        let broken = self.base_is_broken(&ticket, &at.onto, &tip);
        if reverted || broken || (age_h > ctx.config.land.max_base_age_hours && !keeps_base) {
            steps::step(format!("rebasing onto {staging} {}", short(&tip)));
            at = Self::rebase_onto_newest(ctx, held, &tip)?;
            tip = at.onto.clone();
            if at.head == at.onto {
                return self.settle_without_commits(ctx, args, held, &mut off);
            }
            changed = ctx.git.changed(&at.onto, &at.head).map_err(io)?;
        }

        let options = RunOptions {
            verb: "land".to_owned(),
            class: Class::Land,
            stage: RunStage::Gate,
            rerun: false,
            ticket: Some(ticket.clone()),
            session: Some(session.clone()),
            reserve: None,
        };

        // Step 3: the verdict for the tree as it is now, or the gate run in it. When the gate
        // hits incomplete families or failed builds at a base older than the tip, the ticket
        // tree is rebased onto the tip for real and the gate runs there once more (see
        // `GateRun::fails_at_older_base`).
        let mut gate_rebases = 0;
        let mut source;
        let mut last_passed: Option<Passed> = None;
        let mut oldest_base = None;
        let mut excused = Excused::new();
        let doubted = Doubted::default();
        let gate_history = std::sync::Arc::new(crate::checks::GateHistory::default());
        self.gate.share_history(&ticket, &gate_history);
        let mut protection = self.protection(ctx, &ticket);
        let mut left_to_replay;
        let mut gate_cause = String::new();
        let judged = loop {
            timeline.next_pass(ctx, &gate_cause);
            Self::refuse_if_policy_changed(ctx)?;
            source = super::watch::Replay::new(&held.path, &at.head);
            protection.cover(&held.path, &at.head);
            let key = VerdictKey {
                tree: ctx.git.tree_id(&held.path).map_err(io)?,
                base: at.onto.clone(),
                settings: verdict_settings(&ctx.config),
            };
            // A whole-gate verdict does not identify which checks passed. Run the gate
            // for a repair so the landing can carry the result keys for its regressions.
            let whole = reverted || off.any() || off.has_regressions();
            let found = if whole {
                None
            } else {
                self.found_verdict(ctx, &ticket, &held.path, &key, &at, &changed)
            };
            if let Some(rebased::Found { verdict, on, left }) = found {
                left_to_replay = left;
                break Judged::Reused {
                    age_s: ctx.clock.now().seconds_since(verdict.passed_at).max(0.0),
                    on,
                    families: verdict.families,
                    deferred_builds: verdict.deferred_builds,
                    displaced_catches: verdict.displaced_catches,
                };
            }
            // An earlier run of this landing that was cut off may have passed this very gate.
            let saved = timeline.saved_gate(ctx, &at, &off);
            // A conflict already on staging makes this gate's result unusable. Keep a
            // clean replay for the push path if neither commit changes while the gate runs.
            if at.onto != tip {
                tip = replay_candidate(self, ctx, &source, &tip)?.onto;
            }
            let tree = GateTree {
                tree: held.tree.clone(),
                path: held.path.clone(),
            };
            // A pass that ended with a rebase left a note too, so it is found here.
            let reworked = (!whole)
                .then(|| self.reworked(ctx, &ticket, &held.path, &at, &changed))
                .flatten();
            oldest_base = reworked.as_ref().map(|r| r.since.clone()).or(oldest_base);
            let carried = match (&reworked, &last_passed) {
                (Some(reworked), _) => Some(reworked.carried.clone()),
                (None, Some(last)) => last.carried(ctx, &at.head, &changed, None).map_err(io)?,
                (None, None) => None,
            };
            let seed = |outputs: &[String]| {
                if let Some(seeded) = self
                    .trees
                    .seed_for_gate(&held.tree, &built, &at.head, outputs)
                {
                    steps::step(format!("{} starts from a copy of {seeded}", held.tree));
                }
            };
            let pass = super::base::Pass {
                repair: None,
                holder: &holder,
                tree: &tree,
                borrowable: false,
                rebased: &at,
                options: &options,
                carried: carried.as_ref(),
                earlier: reworked
                    .as_ref()
                    .map(|r| &r.passed)
                    .or(last_passed.as_ref()),
                onto_tip: at.onto == tip,
                replays: true,
                own: off.open(),
                turns: None,
                set_aside: None,
                doubted: &doubted,
                history: &gate_history,
            };
            let saved = saved.map(|saved| {
                excused = saved.excused;
                oldest_base = saved.since;
                saved.gated
            });
            // What a gate finished before it failed or was ended is kept for the next one.
            let note = |ended: &Result<GateRun, MovedTip>, excused: &Excused| {
                let gated = match ended {
                    Ok(gated) => gated,
                    Err(moved) => &*moved.partial,
                };
                let left = older_base::left_to_replay(excused, Some(&ticket), off.open());
                let since = oldest_base.clone();
                self.note_unstored(ctx, &ticket, &key, &at.head, (gated, false), left, since);
            };
            // Watch the previously failed checks too. They can take as long as the gate.
            let resumed = saved.is_some();
            let result = match saved {
                Some(saved) => Ok(saved),
                None => super::watch::unless_settled(
                    ctx,
                    &source,
                    &tip,
                    &|| self.frozen_mid_gate(ctx, held, &session, &ticket, &|| false),
                    || {
                        timeline.start_gate(ctx, &self.records);
                        steps::step(format!("running the gate in {}", held.tree));
                        if let Some(refused) =
                            self.recheck_first(ctx, &tree, &at.head, &options, &excused)
                        {
                            return Ok(refused);
                        }
                        self.gate_pass(ctx, &pass, &mut excused, Some(&seed))
                    },
                )
                .or_else(|(settled, ended)| {
                    note(&ended, &excused);
                    self.ended_gate(ctx, &source, settled, ended)
                })?,
            };
            if !matches!(&result, Ok(gated) if gated.run.passed()) {
                note(&result, &excused);
            }
            built = at.head.clone();
            if steps::stop_requested() {
                return Err(stopped());
            }
            let gated = match result {
                Ok(gated) if !gated.fails_at_older_base => gated,
                moved => {
                    let (partial, why) = match moved {
                        Err(MovedTip {
                            tip: current_tip,
                            partial,
                            cause,
                        }) => {
                            let why = format!("{staging} moved to {} {cause}", short(&current_tip));
                            tip = current_tip;
                            (*partial, why)
                        }
                        Ok(gated) => {
                            let why = gated.base.clone().unwrap_or_else(|| {
                                format!(
                                    "checks were incomplete at the base {}, which is older than \
                                     the tip: {}",
                                    short(&at.onto),
                                    gated.incomplete_text()
                                )
                            });
                            // `staging` may have moved while the failures were compared.
                            tip = Self::staging_tip(ctx, Stage::BeforePush)?;
                            // No replay runs for this pass, so the next gate judges what it left.
                            let failed =
                                older_base::left_to_replay(&excused, Some(&ticket), off.open());
                            (without_failed_families(gated, &failed), why)
                        }
                    };
                    if gate_rebases >= MAX_GATE_REBASES {
                        return Err(gave_up(&[
                            line(
                                "failed",
                                format!(
                                    "gave up after {MAX_GATE_REBASES} rebases, each followed \
                                         by the whole gate (last: {why})"
                                ),
                            ),
                            line("next", "run ignite land again"),
                        ]));
                    }
                    gate_rebases += 1;
                    gate_cause = format!("{why}; rebasing onto {staging} {}", short(&tip));
                    if let Some(passed) = partial_passed(&at.head, &changed, partial) {
                        last_passed = Some(passed);
                    }
                    excused.clear();
                    Self::refuse_if_policy_changed(ctx)?;
                    steps::step(format!("rebasing onto {staging} {}", short(&tip)));
                    at = Self::rebase_onto_newest(ctx, held, &tip)?;
                    tip = at.onto.clone();
                    if at.head == at.onto {
                        return Err(nothing_to_land(&staging));
                    }
                    changed = ctx.git.changed(&at.onto, &at.head).map_err(io)?;
                    continue;
                }
            };
            // Only the gate record precedes the checkpoint. Repairs and verdict storage follow it.
            if !resumed {
                self.observe_gate(&options, &gated, &excused);
                if !fixed_lints
                    && let Some(commit) =
                        self.fix_lints(ctx, held, &mut at, &mut changed, &gated)?
                {
                    fixed_lints = true;
                    formatted.get_or_insert_default().fixed = Some(commit);
                    gate_cause = "the lints the checks reported were fixed".to_owned();
                    // The next pass runs only the checks whose inputs the fix changed, and the
                    // ones that failed.
                    last_passed = partial_passed(&built, &changed, gated).or(last_passed);
                    continue;
                }
                if let Some(failed) = self.gate_refusal(ctx, &ticket, &at, &gated, &held.path) {
                    let failed = timeline.onto(ctx.clock.now(), failed, gated.seconds);
                    return Err(Box::new(match &formatted {
                        Some(done) => done.onto(failed),
                        None => failed,
                    }));
                }
                let since = oldest_base.clone();
                let saved = SavedGate::new(ctx, &at, &off, &gated, &excused, since);
                self.records.save_gate(&ticket, saved);
            }
            self.require_repairs(ctx, &tree, &options, &repairs, &gated)?;
            off.note(&gated.run);
            off.note_known(&gated, &ticket);
            left_to_replay = older_base::left_to_replay(&excused, Some(&ticket), off.open());
            let stored = if left_to_replay.is_empty() {
                let noted = key.clone();
                match self.gate.remember(ctx, &tree, key, at.head.clone(), &gated) {
                    Ok(()) => {
                        self.note_verdict(ctx, &ticket, &noted, &at.head, oldest_base);
                        "stored for this tree".to_owned()
                    }
                    Err(error) => format!("not stored: {error}"),
                }
            } else {
                // A verdict at the hub could not tell every daemon to run them on its replay.
                let left = left_to_replay.clone();
                let ran = (&gated, true);
                self.note_unstored(ctx, &ticket, &key, &at.head, ran, left, oldest_base);
                format!(
                    "kept for this ticket on this machine: {} of its checks could not be \
                     judged at the base and run on the replay",
                    left_to_replay.len()
                )
            };
            break Judged::Ran {
                gated: Box::new(gated),
                stored,
            };
        };

        self.list_retired(ctx, held, &mut off, &options);
        let settled = off.settle(&ticket)?;
        let switch_on = settled.switch_on;
        let retire = settled.retire;
        let still_failing = settled.still_failing;
        let replay_checks = &ctx.config.land.recheck_on_overlap;
        let ticket_paths: HashSet<&str> = if replay_checks.is_empty() {
            HashSet::new()
        } else {
            changed.iter().map(String::as_str).collect()
        };
        let replay_families = self.replay_families(ctx, &judged, &changed);
        // The base the change was judged on: the branch's own, or a reused verdict's earlier one.
        let gated_on = judged.gated_on(&at.onto).clone();
        // Step 4: replay, check overlapping edits, then take the lease and push.
        let gate_s = match &judged {
            Judged::Ran { gated, .. } => gated.seconds,
            Judged::Reused { .. } => 0.0,
        };
        let mut passes = 0;
        let mut last_cause = String::new();
        // A landing that keeps losing the tip holds the lease through a whole pass (see `turn`).
        let mut turns = turn::Turns::by_verdict(doubted, timeline.began());
        loop {
            timeline.next_pass(ctx, &last_cause);
            if let Some(gave_up) = turns.gives_up(passes, &staging, &last_cause) {
                return Err(gave_up);
            }
            passes += 1;
            // Before the wait for a turn at the lease, and again once the tip is fetched.
            Self::refuse_if_policy_changed(ctx)?;
            turns.weigh(ctx, gate);
            let limit = turns.recheck_limit();
            self.begin_pass(ctx, &holder, &ticket, &mut turns, &mut timeline, limit)
                .map_err(io)?;
            let tip = Self::staging_tip(ctx, Stage::BeforeChecks)?;
            Self::refuse_if_policy_changed(ctx)?;
            let candidate = replay_candidate(self, ctx, &source, &tip)?;
            let tip = candidate.onto.clone();
            let (tip, candidate) = if passes > 1 {
                let replay = |tip: &Commit| replay_candidate(self, ctx, &source, tip);
                let on_tip = (tip, candidate);
                let who = (&*holder, &ticket);
                let (turns, timeline) = (&mut turns, &mut timeline);
                self.past_protected(ctx, who, &held.path, on_tip, turns, timeline, replay)?
            } else {
                (tip, candidate)
            };
            let Rebased {
                onto,
                head: replayed,
                landed_since,
            } = candidate;
            let (mut replay_lines, mut replay_passes) = (Vec::new(), Vec::new());
            let overlaps = gated_on != onto
                && !ticket_paths.is_empty()
                && ctx
                    .git
                    .changed(&gated_on, &onto)
                    .map_err(io)?
                    .iter()
                    .any(|path| ticket_paths.contains(path.as_str()));
            let mut named = if overlaps {
                replay_checks.clone()
            } else {
                Vec::new()
            };
            let required = repairs.iter().filter(|_| at.head != replayed);
            for check in required.chain(&left_to_replay) {
                if !named.contains(check) {
                    named.push(check.clone());
                }
            }
            // The gate never compiled the change together with the commits landed since its
            // base, so a build family it judged runs again on the replay, where both touch it.
            // So do the checks the change names for its replay.
            // Text merged from both sides' additions is linted whatever the settings say.
            let merged = source.merged(ctx, &tip).map_err(io)?;
            let linted = Self::with_lint(ctx, &replay_families, merged.is_some());
            let (families, sides) = self
                .replayed_builds(ctx, &linted, &gated_on, &at, (&onto, &replayed))
                .map_err(io)?;
            // The gate passed the held checks on its own base only (see `held`).
            let rechecks_held = gated_on != onto;
            let recheck = recheck::Recheck {
                source: &source,
                held: if rechecks_held { &switch_on } else { &[] },
                repairs: &repairs,
                checks: &named,
                left: &left_to_replay,
                families: &families,
                tree_families: &families,
                sides: &sides,
                known: &[],
                merged: merged.as_deref(),
                gated_on: &gated_on,
            };
            // With no family to run, nothing would look at merged text.
            if families.is_empty()
                && let Some(refusal) = recheck.unlinted(ctx, &onto, &[])
            {
                return Err(refusal);
            }
            if !recheck.is_empty() {
                let candidate = Rebased {
                    onto: onto.clone(),
                    head: replayed.clone(),
                    landed_since,
                };
                match self
                    .check_replay(
                        ctx, &holder, &candidate, &recheck, &options, &switch_on, &mut turns,
                    )
                    .map_err(|failure| {
                        if failure.exit == Exit::CheckFailed {
                            Box::new(timeline.onto(ctx.clock.now(), *failure, gate_s))
                        } else {
                            failure
                        }
                    })? {
                    recheck::Checked::Ready(lines, passes, cleared) => {
                        turns.settled(&mut left_to_replay, &cleared, true);
                        (replay_lines, replay_passes) = (lines, passes);
                    }
                    recheck::Checked::Moved(now, cleared) => {
                        turns.settled(&mut left_to_replay, &cleared, false);
                        last_cause = turns.moved_in_comparison(&tip, &now);
                        continue;
                    }
                    recheck::Checked::EndedEarly(ended) => {
                        turns.settled(&mut left_to_replay, &ended.passed, false);
                        last_cause = ended.why;
                        continue;
                    }
                }
            }
            replay_lines.extend(merged.as_deref().map(lines::merged_line));
            let commit = (&*held.path, &replayed, &tip);
            let taken = self.push_lease(ctx, &holder, &ticket, commit, &mut turns);
            let lease = match taken.map_err(io)? {
                Ok(lease) => lease,
                Err(lost) => {
                    last_cause = lost;
                    continue;
                }
            };
            let now = Self::staging_tip(ctx, Stage::BeforePush)?;
            if now != tip {
                last_cause = lease.tip_moved(&tip, &now);
                turns.weigh(ctx, gate);
                turns.keep_lease(lease);
                continue;
            }
            let heard = self.refuse_if_frozen(ctx, held, &session, &ticket, true, &|| false)?;

            let note = match &args.note {
                Some(note) => note.clone(),
                None => self
                    .trees
                    .subjects(&held.path, &onto, &replayed)
                    .map_err(io)?
                    .join("\n"),
            };
            let files = ctx.git.changed(&onto, &replayed).map_err(io)?;
            Self::check_scope(ctx, &ticket, &files, Some(&lease))?;
            let mut work = LandedWork {
                bundle: Vec::new(),
                commits: self
                    .trees
                    .commits(&held.path, &onto, &replayed)
                    .map_err(io)?,
                files,
                note: note.clone(),
                // The full gate passed on `gated_on`. A tip round may revert the combination
                // with newer commits for a check that was not run on the replay
                // (`[revert] replayed`).
                gated_base: (gated_on != onto).then(|| gated_on.clone()),
                displaced_catches: judged.displaced_catches().to_vec(),
                repair_passes: match &judged {
                    Judged::Ran { gated, .. } => off.repair_passes(&gated.run),
                    Judged::Reused { .. } => Vec::new(),
                },
                replay_passes,
                emergency_heard: Some(heard),
            };
            self.bundle(ctx, held, &onto, &replayed, &mut work)?;
            let mut record = LandingRecord {
                landed: super::message::landed_message(
                    ctx,
                    ticket.clone(),
                    session.clone(),
                    &onto,
                    &replayed,
                    work,
                    args.fresh,
                    switch_on.clone(),
                    retire.clone(),
                    still_failing.clone(),
                    self.gate.gate_history(&options, &[], &[]),
                ),
                commit: replayed.clone(),
                state: RecordState::Pushing,
                written_at: Some(ctx.clock.now()),
                tree: Some(held.tree.clone()),
            };
            // From here the order is `land_checked`'s: refuse `ignite stop`, write the record,
            // push, and record the push either way before the daemon may restart.
            if !record.begin_push(&staging) {
                return Err(stopped());
            }
            let critical = steps::critical();
            self.records.write(&record).map_err(io)?;
            steps::step(format!("pushing {} to {staging}", short(&replayed)));
            match self.push_once(ctx, &held.path, &replayed) {
                Ok(Push::Pushed { .. }) => {
                    record.pushed(ctx.clock.now());
                    self.records.write(&record).map_err(io)?;
                    drop(critical);
                }
                Ok(Push::Rejected { reason }) => {
                    steps::allow_stop();
                    last_cause = reason;
                    self.records
                        .remove_if(&ticket, &record.commit)
                        .map_err(io)?;
                    continue;
                }
                Err(error @ Error::Conflict(_)) => {
                    self.records
                        .remove_if(&ticket, &record.commit)
                        .map_err(io)?;
                    return Err(io(error));
                }
                // The push may have reached the remote: the record stays `pushing` for the next
                // landing or the daemon's sender to settle.
                Err(error) => return Err(super::unanswered::push(ctx, &replayed, &error)),
            }
            drop(lease);
            turns.kept.free();
            let settled = self.settle_parked(ctx, req, held, &record, &at.head);
            let mut lines = judged_lines(&judged, &gated_on);
            lines.push(line(
                "rebased",
                format!(
                    "onto {staging} {} without a checkout: {landed_since} commits landed since {}",
                    short(&onto),
                    short(&at.onto)
                ),
            ));
            lines.extend(replay_lines);
            if let Some(formatted) = &formatted {
                lines.extend(formatted.line());
                lines.extend(formatted.warnings());
            }
            lines.extend(timeline.lines(ctx.clock.now(), gate_s));
            let mut reply = Self::reply(ctx, &record, settled, None, Some(&note));
            reply.text = format!("{}{}", render(&lines), reply.text);
            if let Some(object) = reply.json.as_mut().and_then(|j| j.as_object_mut()) {
                object.insert("passes".to_owned(), json!(passes));
                object.insert(
                    "verdict".to_owned(),
                    json!(matches!(judged, Judged::Reused { .. })),
                );
                object.insert("landing".to_owned(), timeline.json(ctx.clock.now()));
            }
            return Ok(reply);
        }
    }

    /// Step 5 for a landing pushed earlier, whose ticket tree is released parked at its own
    /// `HEAD`: the pushed commit was rebased in the object database and never checked out.
    fn finish_parked(
        &self,
        ctx: &Context,
        req: &Request,
        held: &TicketTree,
        record: &LandingRecord,
        park_at: &Commit,
    ) -> Reply {
        let settled = self.settle_parked(ctx, req, held, record, park_at);
        Self::reply(ctx, record, settled, None, None)
    }
}
