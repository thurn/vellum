//! Sending a verb to the machine's daemon and returning its reply.
//!
//! Verbs that no ticket has built yet are listed in [`NOT_BUILT`] with the title of the ticket
//! that builds each; the client answers those itself, without the daemon. A ticket that
//! implements a verb deletes its row.

use std::path::PathBuf;
use std::time::Instant;

use ignite_core::ids::SessionId;
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_daemon::server::Cut;

use crate::reattach::SocketDaemon;

/// The verbs nobody has built yet, with the owning ticket's title.
pub const NOT_BUILT: &[(&str, &str)] = &[];

/// How long the daemon may hold a reply before answering with a handle, below the agents'
/// tool timeout.
pub const DEFAULT_WAIT_S: u32 = 540;

/// The explicit override and the IDs that the desktop apps and CLIs use to address their sessions.
/// `CLAUDE_CODE_SESSION_ID` comes last: Claude Code sets it in every session, including a desktop
/// app session, whose `CLAUDE_CODE_HOST_SESSION_ID` is the ID the app shows, and a pool worker,
/// whose `IGNITE_SESSION` names it. Alone, it names a Claude Code session started in a terminal,
/// which is how agents work on Linux, where the desktop app does not run.
pub const SESSION_VARIABLES: &[&str] = &[
    "IGNITE_SESSION",
    "CLAUDE_CODE_HOST_SESSION_ID",
    "CODEX_THREAD_ID",
    "ANTIGRAVITY_CONVERSATION_ID",
    "CLAUDE_CODE_SESSION_ID",
];

/// Verbs sent without the asking session, which names its session in its arguments instead.
/// The daemon records each session's current command, and `turn-ended`, which a session's
/// `Stop` hook runs, would replace a running background `land` there and look like a command
/// that ended.
pub const UNRECORDED_VERBS: &[&str] = &["turn-ended"];

/// The reply for a verb nobody has built, if `verb` is one.
pub fn not_built(verb: &str) -> Option<Reply> {
    NOT_BUILT
        .iter()
        .find(|(name, _)| *name == verb)
        .map(|(_, owner)| Reply::text(Exit::Usage, format!("not implemented: {owner}")))
}

/// The session named by the environment.
pub fn session_from_env(lookup: impl Fn(&str) -> Option<String>) -> Option<SessionId> {
    SESSION_VARIABLES
        .iter()
        .filter_map(|name| lookup(name))
        .find_map(|value| SessionId::new(value).ok())
}

/// The arguments typed after the verb, without the global `--json` flag. A `--json` after
/// `--` belongs to the command that `ignite run` starts, so it stays.
pub fn args_after_verb(raw: &[String], verb: &str) -> Vec<String> {
    let start = raw
        .iter()
        .position(|arg| arg == verb)
        .map_or(raw.len(), |i| i + 1);
    let args = &raw[start..];
    let own = args
        .iter()
        .position(|arg| arg == "--")
        .unwrap_or(args.len());
    let (ignites, commands) = args.split_at(own);
    ignites
        .iter()
        .filter(|arg| *arg != "--json")
        .chain(commands)
        .cloned()
        .collect()
}

/// The request the client sends for a verb.
pub fn request(verb: &str, raw: &[String], cwd: PathBuf, session: Option<SessionId>) -> Request {
    Request {
        verb: verb.to_owned(),
        args: args_after_verb(raw, verb),
        cwd,
        session,
        wait_s: DEFAULT_WAIT_S,
        pid: Some(std::process::id()),
    }
}

/// Sends the request to the machine's daemon over its socket and reads its reply, keeping it
/// across a restart of the daemon (see [`crate::reattach`]). A daemon that cannot be reached is
/// a configuration error.
pub fn send(request: &Request) -> Reply {
    send_mode(request, false, false)
}

/// The verbs whose client prints each step as it starts, and each check found failing, before
/// the reply. A failure in a family that ends early is then seen while slower families still run.
/// A `run` prints only a wait for the session's own command, which the caller may want to stop.
pub const SHOWS_STEPS: &[&str] = &["audit", "check", "land", "run", "test", "wait"];

/// [`send`], printing each step of the verb on its own `step` line, and each check found failing
/// on a `failing` line, as the daemon reports them. Once a line cannot be written (the reader of a
/// pipe has gone), no more are printed, and the reply is still awaited.
pub fn send_showing_steps(request: &Request) -> Reply {
    send_mode(request, true, false)
}

/// Sends a cloud command using the socket's admission handshake.
pub fn send_cloud(request: &Request, show_steps: bool) -> Reply {
    send_mode(request, show_steps, true)
}

/// Runs on behalf of the fleet daemon, using its local socket and keeping its handle local.
pub fn follow_fleet_run(args: &[String], cwd: PathBuf) -> Reply {
    let request = Request {
        args: args.to_vec(),
        ..request("run", &[], cwd, None)
    };
    let socket = ignite_daemon::server::default_socket();
    let mut daemon = SocketDaemon {
        socket: socket.to_string_lossy().into_owned(),
        started: Instant::now(),
        cloud: false,
    };
    crate::reattach::follow(&mut daemon, request).unwrap_or_else(|cut| {
        Reply::text(
            Exit::Unreachable,
            format!(
                "failed   the fleet machine's daemon did not answer: {}",
                cut.error
            ),
        )
    })
}

fn send_mode(request: &Request, show_steps: bool, cloud: bool) -> Reply {
    use std::io::Write as _;
    let mut open = true;
    let mut show = |text: &str| {
        if open && shows(&request.verb, text) {
            let mut out = std::io::stdout().lock();
            open = writeln!(out, "{}", progress_line(text))
                .and_then(|()| out.flush())
                .is_ok();
        }
    };
    let progress = show_steps.then_some(&mut show as &mut dyn FnMut(&str));
    let socket = ignite_daemon::server::default_socket();
    let mut daemon = SocketDaemon {
        socket: socket.to_string_lossy().into_owned(),
        started: Instant::now(),
        cloud,
    };
    crate::reattach::send(&mut daemon, request, progress)
        .unwrap_or_else(|cut| unreachable_daemon(&socket, &cut))
}

/// Whether the client of `verb` prints this progress text.
fn shows(verb: &str, text: &str) -> bool {
    verb != "run" || text.starts_with("waiting for your own ")
}

/// The line printed for a progress text from the daemon: `failed <check>` (see the daemon's
/// `steps::note_failed`) as `failing  <check>`, anything else as a step.
fn progress_line(text: &str) -> String {
    for (prefix, label) in [
        ("First confirmed failure · ", "detail"),
        ("Gate summary · ", "summary"),
        ("Previous gate on these files · ", "previous"),
    ] {
        if let Some(detail) = text.strip_prefix(prefix) {
            return format!("{label:<9}{detail}");
        }
    }
    match text.strip_prefix("failed ") {
        Some(check) => format!("failing  {check}"),
        None => format!("step     {text}"),
    }
}

fn unreachable_daemon(socket: &std::path::Path, cut: &Cut) -> Reply {
    Reply::text(
        Exit::Usage,
        format!(
            "failed   the daemon at {} did not answer: {}\nnext     ignite doctor",
            socket.display(),
            cut.error
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn a_run_prints_only_a_wait_for_the_sessions_own_command() {
        assert!(shows("run", "waiting for your own test T-1 (rust, 49 min)"));
        assert!(!shows("run", "waiting for 8 cores"));
        assert!(shows("test", "waiting for 8 cores"));
    }

    #[test]
    fn a_failed_check_prints_on_a_failing_line() {
        assert_eq!(progress_line("failed clippy:x"), "failing  clippy:x");
        assert_eq!(
            progress_line("First confirmed failure · unit:a · src/a.py:3\nwrong result"),
            "detail   unit:a · src/a.py:3\nwrong result"
        );
        assert_eq!(
            progress_line("running 3 checks of rust"),
            "step     running 3 checks of rust"
        );
    }

    #[test]
    fn every_verb_is_built() {
        assert!(not_built("gate").is_none());
        assert!(not_built("nonsense").is_none());
    }

    #[test]
    fn the_table_is_sorted_and_unique() {
        let names: Vec<_> = NOT_BUILT.iter().map(|(name, _)| *name).collect();
        let mut sorted = names.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(names, sorted);
    }

    #[test]
    fn forwards_the_arguments_after_the_verb() {
        let raw = strings(&["ignite", "--json", "land", "-m", "a note", "--json"]);
        assert_eq!(args_after_verb(&raw, "land"), ["-m", "a note"]);
        let request = request("land", &raw, PathBuf::from("/t"), None);
        assert_eq!(request.wait_s, DEFAULT_WAIT_S);
    }

    #[test]
    fn a_runs_command_keeps_its_own_json_flag() {
        let raw = strings(&["ignite", "run", "--json", "--", "echo", "--json", "x"]);
        assert_eq!(args_after_verb(&raw, "run"), ["--", "echo", "--json", "x"]);
    }

    #[test]
    fn the_session_comes_from_the_first_variable_set() {
        let env = |name: &str| match name {
            "CLAUDE_CODE_HOST_SESSION_ID" => Some("local_abc".to_owned()),
            _ => None,
        };
        assert_eq!(session_from_env(env).unwrap().as_str(), "local_abc");
        let thread = "0196857d-2f65-709b-b98e-bf84c11aa637";
        let codex = |name: &str| match name {
            "CODEX_THREAD_ID" => Some(thread.to_owned()),
            "CODEX_SESSION_ID" => Some("different-id".to_owned()),
            _ => None,
        };
        assert_eq!(session_from_env(codex).unwrap().as_str(), thread);
        let agy_id = "862f746a-45c5-4ba7-8436-2cd1c0f50782";
        let agy = |name: &str| match name {
            "ANTIGRAVITY_CONVERSATION_ID" => Some(agy_id.to_owned()),
            _ => None,
        };
        assert_eq!(session_from_env(agy).unwrap().as_str(), agy_id);
        let terminal = "59391641-5fb0-449d-ae18-bef84f0198bf";
        let claude_cli = |name: &str| match name {
            "CLAUDE_CODE_SESSION_ID" => Some(terminal.to_owned()),
            _ => None,
        };
        assert_eq!(session_from_env(claude_cli).unwrap().as_str(), terminal);
        let desktop = |name: &str| match name {
            "CLAUDE_CODE_HOST_SESSION_ID" => Some("local_abc".to_owned()),
            "CLAUDE_CODE_SESSION_ID" => Some(terminal.to_owned()),
            _ => None,
        };
        assert_eq!(session_from_env(desktop).unwrap().as_str(), "local_abc");
        let both = |name: &str| Some(format!("{name}-value"));
        assert_eq!(
            session_from_env(both).unwrap().as_str(),
            "IGNITE_SESSION-value"
        );
        assert!(session_from_env(|_| None).is_none());
    }
}
