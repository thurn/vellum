//! Tells the hub that a build fails at `staging`, so that one ticket repairs it and each landing
//! that meets it can name that ticket. The landing that finds it is otherwise the only one to know,
//! and every worker would write the repair again.

use std::sync::mpsc;
use std::time::Duration;

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::hub::BrokenBuildReport;

use super::env::CheckVerdict;
use crate::server::Context;

/// The longest a landing waits to learn the ticket. A hub that takes longer is left to answer
/// after the landing has gone on without its name.
const NAME_WAIT: Duration = Duration::from_secs(5);

/// Reports `base`, what `check` did at the `staging` commit `commit`, if it is a build with known
/// compiler errors. Returns the ticket that the hub filed for them, when it answers in time.
pub(super) fn report(
    ctx: &Context,
    ticket: Option<&TicketId>,
    commit: &Commit,
    base: &CheckVerdict,
) -> Option<TicketId> {
    if !base.build_failed || base.compile_errors.is_empty() {
        return None;
    }
    let report = BrokenBuildReport {
        ticket: ticket?.clone(),
        check: base.check.clone(),
        commit: commit.clone(),
        errors: base.compile_errors.clone(),
    };
    let hub = ctx.hub.clone();
    let (answer, answered) = mpsc::channel();
    std::thread::spawn(move || {
        // Nothing depends on the report: a hub that cannot take it changes nothing.
        if let Ok(filed) = hub.broken_build(&report) {
            let _ = answer.send(filed.ticket);
        }
    });
    answered.recv_timeout(NAME_WAIT).ok()
}

/// What a refusal or a reply line adds about `filed`, the ticket that repairs `staging`, for the
/// landing of `own`.
pub(super) fn filed_note(filed: Option<&TicketId>, own: Option<&TicketId>) -> String {
    match filed {
        Some(filed) if Some(filed) != own => {
            format!("; {filed} is filed to repair it, so do not repair it here")
        }
        _ => String::new(),
    }
}
