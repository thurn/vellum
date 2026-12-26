//! `ignite turn-ended` in a cloud session: the turn-end rule of `ignite guide cloud-worker`.
//!
//! A cloud worker that ended its turn holding its ticket with nothing running used to be caught
//! only by the launcher's silence rule (`cloud_launch`): a wake message after 30 minutes and the
//! ticket taken back 30 minutes later, with no note from the worker. The repository's `Stop` hook
//! now calls this verb when the container holds a cloud session file, and it decides as the
//! fleet's `turn-ended` (`dispatchd_turn`) does for a desktop worker:
//!
//! - `pass` when the session named is not this container's session, when the process that stopped
//!   (`--transcript`) is not the worker but another Claude that the worker started, such as a
//!   reviewer (`ignite start` saved the worker's own transcript ID in the session file; when
//!   either ID is unknown, the other rules decide), or when the session holds no ticket, or has
//!   something running: an `ignite` verb of the session, or a live process under the session's
//!   own process (`--parent`), such as a background Bash command, which the harness wakes the
//!   worker for when it exits.
//! - `block` at the first stop with the ticket held and nothing running, with the same text a
//!   fleet worker gets. Also when a landing runs that outlived its command, and no process of the
//!   session waits for it: nothing would wake the worker, and the container would freeze with
//!   the landing in it. The worker is told to run `ignite land` again, which joins the landing.
//! - `released` at the second stop (`--again`): the ticket is given back through the cloud
//!   listener's release route with its tree's work saved and the worker's last message as the
//!   note, as `ignite release` in the container does.
//!
//! The session holds its ticket from the launch, so these rules also apply when its
//! `ignite start` failed before it leased a tree. The release then saves no work
//! ([`super::cloud_release`]).
//!
//! Titles do not apply: a cloud session has no desktop app metadata to read a ⛔ title from.

use std::sync::{Arc, OnceLock, Weak};

use ignite_core::cli::decide::{block_text, release_reason};
use ignite_core::ids::TicketId;
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::protocol::hub::ReleaseCause;

use super::cloud_release::CloudHolding;
use crate::claim::Claims;
use crate::cloud::CloudDir;
use crate::server::{Context, Server, Verb};

/// `ignite turn-ended --session <id> [--again] [--note <text>] [--parent <pid>]
/// [--transcript <id>]` in a cloud session's daemon.
pub struct CloudTurnEndedVerb {
    pub holding: Arc<CloudHolding>,
    pub claims: Arc<Claims>,
    /// Set once the server exists, to read the session's running verbs.
    pub server: Arc<OnceLock<Weak<Server>>>,
}

/// The parsed arguments.
#[derive(Debug, Default, PartialEq)]
struct Ended {
    session: Option<String>,
    again: bool,
    note: Option<String>,
    parent: Option<u32>,
    /// The transcript ID of the process that stopped.
    transcript: Option<String>,
}

fn parse(args: &[String]) -> Option<Ended> {
    let mut ended = Ended::default();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--session" => ended.session = Some(args.next()?.clone()),
            "--again" => ended.again = true,
            "--note" => ended.note = Some(args.next()?.clone()),
            "--parent" => ended.parent = Some(args.next()?.parse().ok()?),
            "--transcript" => ended.transcript = Some(args.next()?.clone()),
            _ => return None,
        }
    }
    ended.session.is_some().then_some(ended)
}

/// Whether `stopped` is the transcript of another process than the worker, whose own the session
/// file holds. The file is read each time, because a later `ignite start` may have saved another.
fn is_nested(stopped: Option<&str>) -> bool {
    let env = |name: &str| std::env::var(name).ok();
    let saved = CloudDir::from_env(env).load().ok().flatten();
    let own = saved.and_then(|session| session.transcript);
    matches!((own, stopped), (Some(own), Some(stopped)) if own != stopped)
}

/// What a worker is told that ends its turn while its landing runs and nothing waits for it.
fn unattended(ticket: &TicketId) -> String {
    format!(
        "The landing of {ticket} still runs, but none of your commands waits for it, so nothing \
         would wake you and the container would freeze. Run ignite land again as a background \
         command: it joins that landing and starts no second one. Then end your turn."
    )
}

impl CloudTurnEndedVerb {
    /// The first verb of the session still running in this daemon.
    fn running_verb(&self) -> Option<String> {
        let session = &self.holding.session;
        let server = self.server.get().and_then(Weak::upgrade)?;
        let live = server.steps().live().into_iter().find_map(|activity| {
            let crate::steps::Kind::Verb(verb) = activity.kind() else {
                return None;
            };
            (activity.work().session.as_ref() == Some(session)).then(|| verb.clone())
        });
        live.or_else(|| {
            server
                .current_command(session)
                .filter(|command| command.ended_at.is_none())
                .map(|command| command.verb)
        })
    }

    fn decide(&self, ctx: &Context, ended: &Ended, asker: Option<u32>) -> Reply {
        let pass = |why: &str| Reply::text(Exit::Success, format!("pass     {why}"));
        let session = &self.holding.session;
        if ended.session.as_deref() != Some(session.as_str()) {
            return pass("not this container's cloud session");
        }
        if is_nested(ended.transcript.as_deref()) {
            return pass("another process that the worker started ended its turn");
        }
        let (ticket, leased) = match self.holding.in_tree() {
            Ok(Some(ticket)) => (ticket, true),
            Ok(None) => match self.holding.unleased() {
                Ok(Some(ticket)) => (ticket, false),
                Ok(None) => return pass("holds no ticket"),
                Err(error) => return pass(&format!("cannot tell what it holds: {error}")),
            },
            Err(error) => return pass(&format!("cannot read its tree: {error}")),
        };
        let descendants = ended.parent.and_then(|parent| {
            use ignite_os::occupants::Occupants as _;
            ignite_os::Native.live_descendants(parent, asker).ok()
        });
        if let Some(verb) = self.running_verb() {
            let alone = descendants.as_ref().is_some_and(Vec::is_empty);
            if verb == "land" && alone && !ended.again {
                return Reply::text(Exit::Success, format!("block    {}", unattended(&ticket)));
            }
            return pass(&format!(
                "`ignite {verb}` is still running; the session can wait for it to finish"
            ));
        }
        let running = descendants.unwrap_or_default();
        if !running.is_empty() {
            let pids: Vec<String> = running.iter().map(u32::to_string).collect();
            return pass(&format!(
                "the session's processes {} are still running; it is woken when they end",
                pids.join(", ")
            ));
        }
        if !ended.again {
            return Reply::text(Exit::Success, format!("block    {}", block_text(&ticket)));
        }
        let reason = release_reason(ended.note.as_deref());
        let (released, saved) = if leased {
            let cause = ReleaseCause::TakenBack;
            let released = self
                .claims
                .release_session(ctx, session, &ticket, &reason, cause);
            (released, "its work is saved on the remote")
        } else {
            let released = self
                .claims
                .release_unleased(ctx, session, &ticket, &reason, None, None);
            (released, "no tree held it, so there was no work to save")
        };
        match released {
            Ok(()) => Reply::text(
                Exit::Success,
                format!(
                    "released {ticket} from {session}; {saved}. Stop now: do not claim it or any \
                     other ticket and do not restart its commands."
                ),
            ),
            Err(error) => pass(&format!("could not release {ticket}: {error}")),
        }
    }
}

impl Verb for CloudTurnEndedVerb {
    fn name(&self) -> &'static str {
        "turn-ended"
    }

    fn needs_the_tree_lease(&self) -> bool {
        false
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        match parse(&req.args) {
            Some(ended) => self.decide(ctx, &ended, req.pid),
            None => Reply::text(
                Exit::Usage,
                "usage: ignite turn-ended --session <id> [--again] [--note <text>] [--parent <pid>] \
                 [--transcript <id>]",
            ),
        }
    }
}
