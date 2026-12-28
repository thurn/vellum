//! Probe turns: running one, acting on its result, keeping a pass across a daemon restart, and
//! the order the apps are probed in.
//!
//! The daemon restarts into each release that changes its code, about 28 times a day. It used
//! to withhold an app's slots after every restart until a new probe passed, and on a loaded
//! machine that probe waited for a core behind builds and behind the probes of apps that take no
//! work: on 2026-12-10 multivac offered no `claude` slot for 9 minutes after one restart, with 3
//! slots free and 84 tickets ready. So a pass is stored with the identity of the CLI program it
//! ran, and a restarted daemon keeps it while the program is unchanged and the pass is under
//! [`PASS_KEEPS_S`] old. Probes run without waiting for cores, and the apps the fleet lets take
//! work are probed first.

use std::sync::Arc;
use std::time::UNIX_EPOCH;

use ignite_core::cli::{CliApp, HoldReason, SlotState, TurnEnd, TurnEvents, TurnSpec};
use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;
use ignite_core::traits::{CommandSpec, Result};
use ignite_store::local::rows::CliProbe;
use ignite_store::local::{cli_hold_history, cli_probes, cli_slots};

use super::{
    Health, PROBE_HANG_S, PROBE_PROMPT, Probe, hold_cause, hold_row, parked_by_hold, probe_model,
    reports_plan_usage, store_error,
};
use crate::doctor::{Host as _, NativeHost};
use crate::server::Context;

/// How long a stored pass lets a restarted daemon offer an app's slots without a new probe. A
/// login can lapse without the program changing, so a pass older than a day is probed again.
/// A turn that fails for such a reason also puts the app on a hold, which forgets the pass.
pub const PASS_KEEPS_S: f64 = 86_400.0;

/// Names a CLI program as it is now, from the program name in `[pool.cli.<app>]`; `None` when
/// it cannot be found.
pub type Identify = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// The program on the PATH, its links resolved, with its size and modification time. An update
/// of the CLI changes one of them: the native Claude installer links the command to a file
/// named for its version, and a package manager rewrites the file.
pub fn program_identity(program: &str) -> Option<String> {
    let path = NativeHost.tool_path(program)?;
    let resolved = ignite_os::paths::canonicalize(&path).unwrap_or(path);
    let metadata = std::fs::metadata(&resolved).ok()?;
    let modified = metadata
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_nanos();
    Some(format!(
        "{} {} {modified}",
        resolved.display(),
        metadata.len()
    ))
}

pub(super) struct ProbeTurn {
    pub(super) events: TurnEvents,
    end: TurnEnd,
    started: Timestamp,
}

impl Health {
    /// Uses the same worker-loop wakeup as command completion when a hold ends.
    pub(crate) fn register_worker_handles(&self, handles: Arc<crate::handles::Handles>) {
        let _ = self.worker_handles.set(handles);
    }

    /// Ends `app`'s hold and queues the slots it parked. Each goes to `backing_off` with its
    /// resume time at `now`, keeping its park reason so the next turn checks its claim.
    /// A slot whose last turn printed nothing gets that turn's prompt again. A slot with no
    /// prompt waiting is told its last turn failed. Returns how many slots were queued.
    pub fn end_hold(&self, app: &str, now: Timestamp) -> Result<u32> {
        self.probed().insert(app.to_owned());
        let (ended, resumed) = self
            .pool
            .with_database(|conn| -> ignite_store::Result<(bool, u32)> {
                let tx = conn.transaction()?;
                cli_hold_history::archive(&tx, app, now)?;
                let ended = cli_slots::end_hold(&tx, app)?;
                let mut resumed = 0;
                for mut slot in cli_slots::list(&tx)? {
                    if slot.app != app
                        || slot.state != SlotState::Parked.as_str()
                        || !parked_by_hold(slot.park_reason.as_deref())
                    {
                        continue;
                    }
                    if slot.next_prompt.is_none() {
                        slot.next_prompt = Some(resume_prompt(&tx, &slot)?);
                    }
                    SlotState::BackingOff.as_str().clone_into(&mut slot.state);
                    slot.resume_at = Some(now.to_string());
                    slot.since = Some(now.to_string());
                    cli_slots::put(&tx, &slot)?;
                    resumed += 1;
                }
                tx.commit()?;
                Ok((ended, resumed))
            })
            .map_err(|e| store_error(&e))?;
        if (ended || resumed > 0)
            && let Some(handles) = self.worker_handles.get()
        {
            handles.wake_cli_loop();
        }
        Ok(resumed)
    }

    /// The identity of `name`'s CLI program now.
    fn identity(&self, ctx: &Context, name: &str) -> Option<String> {
        let program = ctx.config.cli_program(name)?;
        (self.identify)(&program.program)
    }

    /// Keeps the pass an earlier daemon stored for `name` when its CLI program is unchanged and
    /// the pass is under [`PASS_KEEPS_S`] old, so its slots are offered without a new probe.
    /// Returns whether it was kept.
    pub(super) fn restore(&self, ctx: &Context, name: &str, now: Timestamp) -> bool {
        let Some(identity) = self.identity(ctx, name) else {
            return false;
        };
        let stored = match self.pool.with_database(|conn| cli_probes::get(conn, name)) {
            Ok(stored) => stored,
            Err(error) => {
                eprintln!("ignite: the last {name} probe not read: {error}");
                return false;
            }
        };
        let kept = stored.is_some_and(|row| {
            row.program == identity
                && Timestamp::parse(&row.passed_at)
                    .is_ok_and(|at| now.seconds_since(at) < PASS_KEEPS_S)
        });
        if kept {
            self.probed().insert(name.to_owned());
        }
        kept
    }

    /// Stores a pass of `name`'s probe with its program's identity, for the next daemon.
    fn remember_pass(&self, ctx: &Context, name: &str, now: Timestamp) -> Result<()> {
        let identity = self.identity(ctx, name);
        self.pool
            .with_database(|conn| match &identity {
                Some(program) => cli_probes::put(
                    conn,
                    &CliProbe {
                        app: name.to_owned(),
                        program: program.clone(),
                        passed_at: now.to_string(),
                    },
                ),
                None => cli_probes::forget(conn, name),
            })
            .map_err(|e| store_error(&e))
    }

    /// `apps` in the order their probes run: first those the fleet lets take unpinned work
    /// and that are on no usage hold, then the rest (pinned only, off, or on a usage hold), each
    /// group in the order given. With no fleet notice stored, the order is unchanged.
    pub(super) fn probe_order<'a>(
        &self,
        apps: &[(&'a str, &'a dyn CliApp)],
        now: Timestamp,
    ) -> Vec<(&'a str, &'a dyn CliApp)> {
        let providers =
            crate::fleet_notice::current(&self.pool).map_or_default(|notice| notice.providers);
        let usage_holds = crate::dispatchd::usage_holds(&self.pool, now);
        let takes_work = |name: &str| {
            providers
                .get(name)
                .copied()
                .unwrap_or_default()
                .takes_ticket(false)
                && !usage_holds.contains_key(name)
        };
        let mut ordered = apps.to_vec();
        ordered.sort_by_key(|&(name, _)| !takes_work(name));
        ordered
    }

    /// Run the one-word turn without changing CLI health. A quota check needs only the
    /// reported windows, even when the plan refused the turn.
    pub(super) fn run_probe(
        &self,
        ctx: &Context,
        name: &str,
        app: &dyn CliApp,
        model: Option<String>,
    ) -> std::result::Result<ProbeTurn, TurnEnd> {
        let failed = |reason, message: String| Err(TurnEnd::Hold { reason, message });
        let Some(program) = ctx.config.cli_program(name) else {
            return failed(
                HoldReason::ProgramMissing,
                format!("ignite.toml has no [pool.cli.{name}] table"),
            );
        };
        let Some(model) = model else {
            return failed(
                HoldReason::ModelRefused,
                format!("[pool.models.{name}] names no model"),
            );
        };
        let spec = TurnSpec {
            app: name.to_owned(),
            program: program.program.clone(),
            args: program.args.clone(),
            model,
            effort: None,
            transcript: None,
            new_transcript: None,
            prompt: PROBE_PROMPT.to_owned(),
        };
        let cwd = self.home.join("probe");
        if let Err(error) = std::fs::create_dir_all(&cwd) {
            return failed(
                HoldReason::StartFailed,
                format!("{} could not be made: {error}", cwd.display()),
            );
        }
        let started = ctx.clock.now();
        let launcher = self.probe_launcher.as_ref().unwrap_or(&ctx.launcher);
        let result = match launcher.try_run(&CommandSpec {
            args: app.command(&spec),
            cwd,
            env: crate::clid::browser::no_browser_env(&self.home)
                .into_iter()
                .chain(crate::clid::start::program_env(program))
                .collect(),
            class: Class::Agent,
            cores: 0,
            resources: Vec::new(),
            grows: false,
            tree: None,
            ticket: None,
            hang_limit_s: Some(PROBE_HANG_S),
            reserve: None,
        }) {
            Ok(result) => result,
            Err(error) => {
                return failed(
                    HoldReason::StartFailed,
                    format!("the supervisor of a probe turn could not start: {error}"),
                );
            }
        };
        let output = std::fs::read_to_string(&result.output).unwrap_or_default();
        let events = app.read(&output);
        let end = if result.hung {
            TurnEnd::Interrupted
        } else {
            app.classify(&events, result.exit)
        };
        Ok(ProbeTurn {
            events,
            end,
            started,
        })
    }

    pub(super) fn probe(&self, ctx: &Context, name: &str, app: &dyn CliApp) -> Probe {
        let ProbeTurn {
            events,
            end,
            started,
        } = match self.run_probe(ctx, name, app, probe_model(&ctx.config, name)) {
            Ok(turn) => turn,
            Err(end) => return Probe::Failed { end },
        };
        if matches!(end, TurnEnd::PlanLimit { .. })
            && !reports_plan_usage(ctx.config.cli_dialect(name))
        {
            return Probe::Failed { end };
        }
        let now = ctx.clock.now();
        if let Err(error) = self.record_usage(ctx, name, &events.usage, now) {
            eprintln!("ignite: usage of a {name} probe not stored: {error}");
        }
        let codex_samples = self.record_codex_usage(ctx, name, &events, Some(started));
        let agy_samples = self.record_agy_usage(ctx, name);
        let limit_samples = if !agy_samples.is_empty() {
            &agy_samples
        } else if !codex_samples.is_empty() {
            &codex_samples
        } else {
            &events.usage
        };
        match end {
            TurnEnd::Clean => Probe::Passed,
            TurnEnd::PlanLimit { window } => {
                if let Err(error) =
                    self.plan_limit(ctx, name, window.as_deref(), limit_samples, now)
                {
                    eprintln!("ignite: plan-limit sample of a {name} probe not stored: {error}");
                }
                Probe::Passed
            }
            end => Probe::Failed { end },
        }
    }

    /// Probes `app` and acts on the result: a pass ends its hold, if any, and lets its slots be
    /// offered; a failure records the probe's time and cause and starts a hold if needed.
    pub(super) fn probe_and_apply(&self, ctx: &Context, name: &str, app: &dyn CliApp) {
        let outcome = self.probe(ctx, name, app);
        let now = ctx.clock.now();
        match &outcome {
            Probe::Passed => match self
                .clear_reported(ctx, name)
                .and_then(|()| self.remember_pass(ctx, name, now))
                .and_then(|()| self.end_hold(name, ctx.clock.now()))
            {
                Ok(resumed) if resumed > 0 => {
                    eprintln!("ignite: a {name} probe passed; {resumed} parked slots queued");
                }
                Ok(_) => {}
                Err(error) => eprintln!("ignite: the {name} CLI hold was not ended: {error}"),
            },
            Probe::Failed { end } => {
                let (reason, message) = hold_cause(end);
                let mut row = hold_row(name, reason, &message, None, now);
                row.probed_at.clone_from(&row.since);
                row.probe_reason = Some(row.reason.clone());
                row.probe_message.clone_from(&row.message);
                if let Err(error) = self.record_hold(&row) {
                    eprintln!("ignite: the {name} CLI hold was not stored: {error}");
                }
            }
        }
    }
}

/// The prompt a slot parked by a hold resumes with when none waits: its last turn's prompt
/// again if that turn printed nothing the transcript kept (the slot has no transcript), else a
/// note that its last turn failed.
fn resume_prompt(
    conn: &rusqlite::Connection,
    slot: &ignite_store::local::rows::CliSlot,
) -> ignite_store::Result<String> {
    if slot.transcript.is_none()
        && let Some(session) = &slot.session
        && let Some(last) = cli_slots::turns(conn, session)?.pop()
    {
        return Ok(last.prompt);
    }
    Ok(
        "Your last turn failed for a reason outside your session (the CLI could not reach its \
        service), and it works again now. Run `ignite status` and continue."
            .to_owned(),
    )
}
