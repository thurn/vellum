//! The guard on a change of the repository's compiler pin (see [`ignite_core::toolchain`]).
//!
//! It runs before a landing rebases or builds anything, and alone as `ignite land --preflight`.
//! It reads the plan, the pins still in use and the compilers the fleet reported, and then runs
//! the candidate checks in the ticket's own tree, which already has the new pin and shares no
//! build output with another ticket.

use ignite_core::config::Config;
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::RunStage;
use ignite_core::protocol::{Class, Outcome};
use ignite_core::toolchain::{Pin, Proposal, Step, Toolchain};
use ignite_core::traits::Error;

use super::{GateTree, Landing, RunOptions, Stop, TicketTree, error_reply, line, render, stop};
use crate::server::Context;
use crate::steps;

type Lines = Vec<(String, String)>;

#[allow(clippy::unnecessary_box_returns, clippy::needless_pass_by_value)]
fn io(error: Error) -> Stop {
    Box::new(error_reply(&error))
}

/// The `[toolchain]` settings of the tree, whose plan can be newer than the main checkout's. A
/// tree without the table, or whose `ignite.toml` this Ignite cannot read, gets the main
/// checkout's, so that no change can remove its own guard.
fn settings(ctx: &Context, held: &TicketTree) -> Option<Toolchain> {
    std::fs::read_to_string(held.path.join("ignite.toml"))
        .ok()
        .and_then(|text| Config::parse("ignite.toml", &text).ok()?.toolchain)
        .or_else(|| ctx.config.toolchain.clone())
}

fn pin_at(ctx: &Context, commit: &Commit, file: &str) -> Result<Pin, String> {
    let text = ctx
        .git
        .read_file(commit, file)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("{file} is missing"))?;
    Pin::parse(&text).map_err(|e| format!("{file}: {e}"))
}

/// The pin at the newest commit of `reference`, with what the reference is.
fn pin_of(ctx: &Context, what: &str, reference: &str, file: &str) -> Result<(String, Pin), String> {
    ctx.git
        .tip(reference)
        .map_err(|e| e.to_string())
        .and_then(|tip| pin_at(ctx, &tip, file))
        .map(|pin| (what.to_owned(), pin))
        .map_err(|e| format!("the compiler of {what} cannot be read: {e}"))
}

#[allow(clippy::unnecessary_box_returns)]
fn refused(mut lines: Lines, problems: Vec<String>) -> Stop {
    lines.insert(
        0,
        line(
            "refused",
            "this change of the pinned compiler is not safe to land yet",
        ),
    );
    lines.extend(problems.into_iter().map(|problem| line("problem", problem)));
    lines.push(line(
        "next",
        "fix each problem as \"Upgrading the compiler\" in the design document says, then run \
         ignite land --preflight",
    ));
    stop(Exit::Usage, &lines)
}

impl Landing {
    /// The base and head of the ticket's change when it edits the toolchain file.
    fn pin_change(
        &self,
        ctx: &Context,
        held: &TicketTree,
        file: &str,
        on_train: bool,
    ) -> Result<Option<(Commit, Commit)>, Stop> {
        // The tip as last fetched is enough to find where the branch began, and an ordinary
        // landing then asks the remote nothing here.
        let tip = match ctx.config.repository.train.as_deref() {
            Some(train) if on_train => ctx.git.tip(train),
            _ => ctx.git.known_tip(&ctx.config.repository.staging),
        }
        .map_err(io)?;
        let edited = self.trees.head(&held.path).map_err(io)?;
        let base = ctx.git.merge_base(&held.path, &edited, &tip).map_err(io)?;
        let changed = ctx.git.changed(&base, &edited).map_err(io)?;
        Ok(changed
            .iter()
            .any(|path| path == file)
            .then_some((base, edited)))
    }

    /// Refuses an asynchronous landing, or the parent of one, that changes the pinned compiler:
    /// its successor would start building with a compiler nothing has checked yet.
    pub(super) fn refuse_stacked_toolchain(
        &self,
        ctx: &Context,
        held: &TicketTree,
    ) -> Result<(), Stop> {
        let Some(settings) = settings(ctx, held) else {
            return Ok(());
        };
        if self.pin_change(ctx, held, &settings.file, false)?.is_none() {
            return Ok(());
        }
        let problem = "a new compiler lands on its own, with ignite land and no --async";
        Err(refused(Vec::new(), vec![problem.to_owned()]))
    }

    /// Checks the ticket's change of the pinned compiler. `Ok` holds the facts it was judged
    /// by, or `None` when the change leaves the toolchain file alone; `Err` is the refusal.
    pub(super) fn check_toolchain(
        &self,
        ctx: &Context,
        on_train: bool,
    ) -> Result<Option<Lines>, Stop> {
        let held = self.held_tree(ctx, true)?;
        let refuse = |problem| refused(Vec::new(), vec![problem]);
        let Some(settings) = settings(ctx, &held) else {
            return Ok(None);
        };
        let file = &settings.file;
        let Some((base, edited)) = self.pin_change(ctx, &held, file, on_train)? else {
            return Ok(None);
        };
        let from = pin_at(ctx, &base, file).map_err(refuse)?;
        let to = pin_at(ctx, &edited, file).map_err(refuse)?;

        let mut unread = Vec::new();
        let repository = &ctx.config.repository;
        let mut refs = vec![("master", repository.master.as_str())];
        if let Some(train) = repository.train.as_deref()
            && ctx.config.train.enabled
        {
            refs.push(("the release train", train));
        }
        let mut in_use = Vec::new();
        for (what, reference) in refs {
            match pin_of(ctx, what, reference, file) {
                Ok(pin) => in_use.push(pin),
                Err(problem) => unread.push(problem),
            }
        }
        let machines = match ctx.hub.fleet_versions() {
            Ok(fleet) => fleet.machines,
            Err(error) => {
                unread.push(format!(
                    "the fleet's compilers cannot be read: {error}; land from a fleet machine"
                ));
                Vec::new()
            }
        };
        let proposal = Proposal {
            from: &from,
            to: &to,
            in_use: &in_use,
            plan: settings.rollout.as_ref(),
            machines: &machines,
            interval_hours: (ctx.config.train.enabled).then_some(ctx.config.train.interval_hours),
            cloud: ctx.config.pool.cloud.is_some(),
            on_train,
            now: ctx.clock.now(),
        };
        let mut problems = proposal.problems();
        problems.extend(unread);
        // The tree must really build with the pin it declares: a variable such as
        // `RUSTUP_TOOLCHAIN` overrides the toolchain file.
        match self.gate.compiler(&held.path) {
            Ok(Some(version)) if version.split(' ').nth(1) != Some(to.channel.as_str()) => {
                problems.push(format!(
                    "the tree declares {} and its compiler is {version}",
                    to.channel
                ));
            }
            Ok(_) => {}
            Err(error) => problems.push(error.to_string()),
        }
        let mut lines = proposal.facts();
        // The candidate checks build with a new compiler, which takes minutes, so they run once
        // nothing else is wrong. The old compiler already passed them.
        if problems.is_empty() && proposal.step() == Step::Upgrade {
            problems = self.failed_candidates(ctx, &held, &settings);
            if problems.is_empty() {
                let count = settings.candidate.len();
                lines.push(line("candidate", format!("{count} checks passed")));
            }
        }
        if problems.is_empty() {
            Ok(Some(lines))
        } else {
            Err(refused(lines, problems))
        }
    }

    fn failed_candidates(
        &self,
        ctx: &Context,
        held: &TicketTree,
        settings: &Toolchain,
    ) -> Vec<String> {
        steps::set_class(Class::Land);
        steps::set_ticket(&held.ticket, held.session.as_ref());
        steps::step("running the candidate checks of the new compiler");
        let options = RunOptions {
            verb: "land".to_owned(),
            class: Class::Land,
            stage: RunStage::Gate,
            rerun: false,
            ticket: Some(held.ticket.clone()),
            session: held.session.clone(),
            reserve: None,
        };
        let tree = GateTree {
            tree: held.tree.clone(),
            path: held.path.clone(),
        };
        let verdicts = self
            .gate
            .run_checks(ctx, &tree, &settings.candidate, &options);
        let verdict = |check: &CheckName| verdicts.iter().find(|v| v.check == *check);
        settings
            .candidate
            .iter()
            .filter_map(|check| match verdict(check) {
                Some(v) if v.outcome == Outcome::Pass => None,
                Some(v) => {
                    let said = v.output.lines().next().unwrap_or_default();
                    Some(format!(
                        "{check} did not pass with the new compiler: {said}"
                    ))
                }
                None => Some(format!(
                    "{check} gave no result; land from a machine that runs its family"
                )),
            })
            .collect()
    }

    /// `ignite land --preflight`: the guard alone. It pushes nothing.
    pub(super) fn preflight(&self, ctx: &Context, on_train: bool) -> Result<Reply, Stop> {
        let lines = self.check_toolchain(ctx, on_train)?.map_or_else(
            || {
                vec![line(
                    "ready",
                    "this change leaves the pinned compiler alone",
                )]
            },
            |mut facts| {
                facts.insert(0, line("ready", "the new compiler pin is safe to land"));
                facts.push(line("next", "ignite land"));
                facts
            },
        );
        Ok(Reply::text(Exit::Success, render(&lines)))
    }
}
