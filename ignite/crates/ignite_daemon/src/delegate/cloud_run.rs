//! A cloud session's `ignite run` that would outlast its container.
//!
//! A cloud container ends any command after two hours
//! ([`CONTAINER_COMMAND_LIMIT_S`]), so an `ignite run` there whose `--hang-limit` is longer never
//! starts locally, where the container would kill it before it finished. Instead ([`start`]):
//!
//! 1. It refuses a checkout with uncommitted changes, because the fleet machine sees only
//!    committed work.
//! 2. It sends the committed work to the hub as the ticket's saved work ([`RunHub::save_head`]).
//! 3. It queues a fleet run at the hub naming that commit, the class, the hang limit and the
//!    `--keep` paths, and a fleet machine runs it (`super::fleet_run`).
//! 4. It waits ([`wait`]), printing each new progress line, and when the result comes, writes the
//!    files the command changed or added under the kept paths into the checkout and deletes those
//!    it deleted, so the checkout looks as if the command had run here.
//!
//! One wait lasts at most [`SESSION_WAIT_S`], under the container's limit. A run still going
//! then ends the wait with exit 5 and the handle `fleet-<id>`, and `ignite wait fleet-<id>`
//! waits again. The hub keeps a finished run's result for hours, so a session between two waits
//! loses nothing.

use std::fmt::Write as _;
use std::path::Path;

use ignite_core::ids::Commit;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::cloud::PROGRESS_INTERVAL_S;
use ignite_core::protocol::delegation::{
    CONTAINER_COMMAND_LIMIT_S, DelegationPending, DelegationRequest, FleetRun, RUN_DELEGATE,
    decode, exceeds_container, is_relative_file,
};
use ignite_core::traits::{Clock, Result};

use crate::supervise::parse_run_args;

/// The longest one wait for a fleet run lasts, in seconds: the container's limit less a quarter
/// of an hour, so the waiting command ends before the container would end it.
pub const SESSION_WAIT_S: u64 = CONTAINER_COMMAND_LIMIT_S - 15 * 60;

/// The prefix of a fleet run's handle, which `ignite wait` in a cloud session recognizes.
pub const HANDLE_PREFIX: &str = "fleet-";

/// What a read of a fleet run's result found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Poll {
    Pending(DelegationPending),
    /// The result as the fleet machine sent it.
    Done(Vec<u8>),
}

/// The hub and the session's saved work, as a fleet run sees them.
pub trait RunHub {
    /// Sends the checkout's committed work to the hub as the ticket's saved work, unless the hub
    /// has it already, and returns the commit.
    fn save_head(&self) -> std::result::Result<Commit, String>;
    /// Queues `request` and returns its id.
    fn submit(&self, request: &DelegationRequest) -> Result<String>;
    /// Reads the result of run `id`, waiting a short while for it.
    fn read(&self, id: &str) -> Result<Poll>;
    /// Tells the hub this session is still working, as a long verb does.
    fn beat(&self);
}

/// Whether the `ignite run` arguments `args` make a run that must go to a fleet machine.
pub fn goes_to_fleet(args: &[String]) -> bool {
    parse_run_args(args).is_ok_and(|args| args.declared && exceeds_container(args.hang_limit_s))
}

/// Runs the `ignite run` with arguments `args` on a fleet machine, for the checkout at `tree`,
/// printing progress lines with `say`. `None` when the run is short enough to run here.
pub fn start(
    hub: &dyn RunHub,
    tree: &Path,
    args: &[String],
    clock: &dyn Clock,
    say: &mut dyn FnMut(&str),
) -> Option<Reply> {
    let parsed = parse_run_args(args).ok()?;
    if !parsed.declared || !exceeds_container(parsed.hang_limit_s) {
        return None;
    }
    let refuse = |text: String| Some(Reply::text(Exit::Usage, format!("failed   {text}")));
    if let Some(path) = parsed.keep.iter().find(|path| !is_relative_file(path)) {
        return refuse(format!(
            "--keep `{path}` is not a path relative to the checkout's root"
        ));
    }
    match ignite_git::changed::uncommitted(tree) {
        Ok(paths) if !paths.is_empty() => {
            let shown: Vec<&str> = paths.iter().take(5).map(String::as_str).collect();
            return refuse(format!(
                "this run's hang limit is over {} hours, longer than a cloud container holds a \
                 command, so it runs on a fleet machine, which sees only committed work; commit \
                 or remove the uncommitted changes first ({}{})",
                CONTAINER_COMMAND_LIMIT_S / 3600,
                shown.join(", "),
                if paths.len() > shown.len() {
                    ", ..."
                } else {
                    ""
                }
            ));
        }
        Ok(_) => {}
        Err(error) => return refuse(format!("the checkout's changes could not be read: {error}")),
    }
    let commit = match hub.save_head() {
        Ok(commit) => commit,
        Err(why) => return refuse(format!("the committed work was not sent to the hub: {why}")),
    };
    let class = serde_json::to_value(parsed.class)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "batch".to_owned());
    let request = DelegationRequest {
        name: RUN_DELEGATE.to_owned(),
        args: parsed.command,
        run: Some(FleetRun {
            commit: commit.clone(),
            class,
            hang_limit_s: parsed.hang_limit_s,
            keep: parsed.keep,
        }),
    };
    let id = match hub.submit(&request) {
        Ok(id) => id,
        Err(error) => {
            return Some(Reply::text(
                exit_of(&error),
                format!("failed   the fleet run was not queued: {error}"),
            ));
        }
    };
    say(&format!(
        "fleet    the hang limit is over {} hours, so a fleet machine runs this at {commit} as \
         {HANDLE_PREFIX}{id}",
        CONTAINER_COMMAND_LIMIT_S / 3600
    ));
    Some(wait(hub, tree, &id, clock, say))
}

/// Waits for fleet run `id` up to [`SESSION_WAIT_S`] and saves its files in the checkout at
/// `tree`, or says how to wait again.
pub fn wait(
    hub: &dyn RunHub,
    tree: &Path,
    id: &str,
    clock: &dyn Clock,
    say: &mut dyn FnMut(&str),
) -> Reply {
    let id = id.strip_prefix(HANDLE_PREFIX).unwrap_or(id);
    let started = clock.now();
    let mut beat_at = started;
    let mut last = DelegationPending {
        state: ignite_core::protocol::delegation::DelegationState::Queued,
        machine: None,
        progress: None,
        last_report_ms: None,
    };
    loop {
        let pending = match hub.read(id) {
            Ok(Poll::Done(body)) => return finish(&body, tree),
            Ok(Poll::Pending(pending)) => pending,
            Err(error) => {
                return Reply::text(
                    exit_of(&error),
                    format!("failed   {HANDLE_PREFIX}{id}: {error}"),
                );
            }
        };
        // A poll or a cloud session beat alone is no evidence that the runner is alive.
        let changed = pending.machine != last.machine || pending.progress != last.progress;
        if changed || pending.last_report_ms > last.last_report_ms {
            let status = if changed { "" } else { " (still running)" };
            say(&format!(
                "fleet    {}{}{status}",
                pending.machine.as_deref().map_or_else(
                    || "waiting for a fleet machine".to_owned(),
                    |m| format!("on {m}")
                ),
                pending
                    .progress
                    .as_deref()
                    .map_or_else(String::new, |p| format!(": {p}"))
            ));
        }
        last = pending;
        let now = clock.now();
        if now.seconds_since(beat_at) >= PROGRESS_INTERVAL_S {
            hub.beat();
            beat_at = now;
        }
        if now.seconds_since(started) >= SESSION_WAIT_S as f64 {
            return Reply::text(
                Exit::Running,
                format!(
                    "running  {HANDLE_PREFIX}{id} still runs{}{}\n\
                     next     run `ignite wait {HANDLE_PREFIX}{id}` to wait again; a container \
                     ends a command after {} hours, so each wait stops before then",
                    last.machine
                        .as_deref()
                        .map_or_else(String::new, |m| format!(" on {m}")),
                    last.progress
                        .as_deref()
                        .map_or_else(String::new, |p| format!(" ({p})")),
                    CONTAINER_COMMAND_LIMIT_S / 3600
                ),
            );
        }
    }
}

/// Saves the files of the result `body` in the checkout at `tree` and says what the run did.
fn finish(body: &[u8], tree: &Path) -> Reply {
    let (result, contents) = match decode(body) {
        Ok(decoded) => decoded,
        Err(error) => return Reply::text(Exit::Usage, format!("failed   the result: {error}")),
    };
    // An older fleet runner can report a local pending reply as if it were a finished run.
    if result.exit == Some(i32::from(Exit::Running.code())) {
        return Reply::text(
            Exit::Usage,
            format!(
                "failed   the fleet machine {} stopped waiting before the run finished",
                result.machine
            ),
        );
    }
    let under = |path: &str| path.split('/').fold(tree.to_path_buf(), |p, s| p.join(s));
    for (file, content) in result.files.iter().zip(contents) {
        let path = under(&file.path);
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, content));
        if let Err(error) = written {
            return Reply::text(Exit::Usage, format!("failed   {}: {error}", path.display()));
        }
    }
    for path in &result.deleted {
        let _ = std::fs::remove_file(under(path));
    }
    let mut text = result.stdout.trim_end().to_owned();
    if !result.stderr.trim().is_empty() {
        text.push('\n');
        text.push_str(result.stderr.trim_end());
    }
    if !result.machine.is_empty() {
        let _ = write!(
            text,
            "\nfleet    ran on {}; saved {} files and deleted {} under the kept paths",
            result.machine,
            result.files.len(),
            result.deleted.len()
        );
    }
    if let Some(error) = &result.error {
        let _ = write!(text, "\nfailed   {error}");
    }
    let exit = result
        .exit
        .and_then(|code| u8::try_from(code).ok())
        .and_then(|code| Exit::try_from(code).ok())
        .unwrap_or(Exit::Usage);
    let exit = if exit == Exit::Success && result.error.is_some() {
        Exit::Usage
    } else {
        exit
    };
    Reply::text(exit, text.trim_start().to_owned())
}

fn exit_of(error: &ignite_core::traits::Error) -> Exit {
    match error {
        ignite_core::traits::Error::Unreachable(_) => Exit::Unreachable,
        _ => Exit::Usage,
    }
}

#[cfg(test)]
#[path = "cloud_run_tests.rs"]
mod tests;
