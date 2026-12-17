//! The emergency check of a landing ([`refusing_landing`]), and two things a landings-only
//! emergency does with a landing beyond refusing it: it lets a change to Ignite's own source
//! through ([`ignite_only`]), and it tells the emergency's ticket about each landing it refuses
//! ([`report_refusal`]).
//!
//! On 2026-12-17 a release train ignored its `verify_minutes` budget, required every check,
//! and its backlog froze landings at 2:12 AM Pacific. A worker had the fix for the train's
//! check selection committed and tested by 3:08 AM, but `ignite land` refused it because of the
//! freeze, and the worker released the ticket to wait the freeze out. The justiciars working the
//! freeze never heard of the fix, and it sat unlanded until the operator noticed at 5:40 AM.

use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;

use ignite_core::ids::{SessionId, TicketId, TreeId};
use ignite_core::protocol::emergency::{Emergency, EmergencyHeard, EmergencyScope, HeardFrom};
use ignite_core::protocol::tickets::{BatchRequest, Operation};
use ignite_core::time::Timestamp;
use ignite_store::local::{pool as settings, trees};

use super::{CLEARED, EVER_HEARD, HEARD};
use crate::handles::lock;
use crate::server::Context;

/// What the emergency check of a landing found (see [`refusing_landing`]).
pub(crate) enum PushCheck {
    /// No emergency refuses the landing; this is what the check heard.
    Clear(EmergencyHeard),
    /// An emergency in force refuses the landing.
    Refused(Emergency),
    /// The hub did not answer and this machine has never heard from it about an emergency,
    /// so nobody can say whether one is in force. The text is the hub's error.
    Unknown(String),
}

/// Whether an emergency refuses a landing of `ticket` by `session`, asked when the landing
/// starts and again just before it pushes. `ignite_only` says whether the landing changes only
/// Ignite's own source, which a landings-only emergency lets through ([`ignite_only`]); it is
/// asked only during one.
///
/// The emergency is checked when `ignite land` starts (see [`Emergencies::before_verb`]), but a
/// gate can run for an hour after that. On 2026-12-04 four landings that a landings-only
/// emergency did not allow reached `staging` after it was declared, one of them from a gate
/// that had started an hour and a half before. So the landing asks again once it holds the
/// staging lease. It asks the hub, because the landing runs in a verb process that hears no
/// heartbeat, and a cloud session hears none at all. An emergency lifted on this machine with
/// `ignite emergency clear --local` refuses nothing here either.
///
/// When the hub cannot answer, a fleet machine uses the emergency its heartbeats last brought,
/// kept in `db`. A machine that has never heard one, which is every cloud session, cannot know,
/// so the landing is refused as [`PushCheck::Unknown`]: before this, such a landing went ahead
/// as if no emergency were in force.
///
/// A refused landing is recorded on the ticket tree's lease as a refusal at the start is, so a
/// release of the ticket during a landings freeze keeps its saved branch for a retry, and is
/// reported on the emergency's ticket ([`report_refusal`]).
pub(crate) fn refusing_landing(
    ctx: &Context,
    db: Option<&Mutex<Connection>>,
    tree: &TreeId,
    session: &SessionId,
    ticket: &TicketId,
    ignite_only: &dyn Fn() -> bool,
) -> PushCheck {
    let at = ctx.clock.now();
    let (from, heard) = match ctx.hub.emergency_in_force() {
        Ok(emergency) => (HeardFrom::Hub, emergency),
        Err(error) => {
            let kept = db.and_then(|db| {
                let conn = lock(db);
                let ever = settings::setting(&conn, EVER_HEARD).ok().flatten()?;
                let heard = settings::setting(&conn, HEARD)
                    .ok()
                    .flatten()
                    .and_then(|json| serde_json::from_str::<Emergency>(&json).ok());
                Some((ever, heard))
            });
            let Some((_, heard)) = kept else {
                return PushCheck::Unknown(error.to_string());
            };
            eprintln!(
                "ignite: the hub did not say whether an emergency is in force, so the landing \
                 uses the one the last heartbeat brought: {error}"
            );
            (HeardFrom::Heartbeat, heard)
        }
    };
    let Some(emergency) = heard.filter(|e| e.active(at)) else {
        return PushCheck::Clear(EmergencyHeard {
            at,
            from,
            emergency: None,
        });
    };
    let cleared = db.and_then(|db| {
        settings::setting(&lock(db), CLEARED)
            .ok()
            .flatten()
            .and_then(|at| Timestamp::parse(&at).ok())
    });
    if cleared == Some(emergency.declared_at)
        || !emergency.refuses_landing(Some(session), Some(ticket))
        || passes_ignite_only(&emergency, ignite_only)
    {
        return PushCheck::Clear(EmergencyHeard {
            at,
            from,
            emergency: Some(emergency),
        });
    }
    if let Some(db) = db
        && let Err(error) = trees::set_landing_refused_by_freeze(
            &lock(db),
            tree.as_str(),
            session.as_str(),
            ticket.as_str(),
            emergency.scope == EmergencyScope::Landings,
        )
    {
        eprintln!("ignite: the refused landing of {ticket} was not recorded: {error}");
    }
    report_refusal(ctx, &emergency, ticket);
    PushCheck::Refused(emergency)
}

/// Whether every path in `changed` is Ignite's own source: the change that `ignite land`
/// sends down the express lane to the release ref, judged by the `[express] paths` of the
/// `ignite.toml` in `tree` as [`crate::land::express::section_in`] reads them, in a repository
/// that has a release ref. Such a change deploys through the release ref and never rides a
/// train or waits for `master`, so holding it does nothing for a landings freeze, and it can
/// be the fix for the freeze's own cause.
pub(crate) fn ignite_only(ctx: &Context, tree: &Path, changed: &[String]) -> bool {
    let repository = &ctx.config.repository;
    repository.release.is_some()
        && repository.release_family.is_some()
        && crate::land::express::section_in(tree, ctx.config.express.as_ref())
            .is_some_and(|express| express.covers(changed))
}

/// [`ignite_only`] for the change the ticket tree at `tree` holds since it left `staging`,
/// uncommitted edits included. A tree git cannot read is not Ignite-only.
pub(crate) fn ignite_only_tree(ctx: &Context, tree: &Path) -> bool {
    let base = ignite_core::refname::tracking_ref(
        &ctx.config.repository.remote,
        &ctx.config.repository.staging,
    );
    ignite_git::changed::worktree(tree, &base)
        .is_ok_and(|changes| ignite_only(ctx, tree, &changes.paths))
}

/// Whether `emergency` lets a landing through because it changes only Ignite's own source. Only
/// a landings-only emergency does: a full emergency stops Ignite's own landings too.
pub(crate) fn passes_ignite_only(emergency: &Emergency, ignite_only: &dyn Fn() -> bool) -> bool {
    emergency.scope == EmergencyScope::Landings && ignite_only()
}

/// The words that mark the comment [`report_refusal`] posts about `ticket`, by which it finds
/// one it posted before.
fn marker(ticket: &TicketId) -> String {
    format!("`ignite land` of {ticket} was refused")
}

/// Posts one comment on the emergency's ticket saying that it refused the landing of `ticket`,
/// so that whoever works the emergency can let through a change that fixes its cause. It posts
/// once per ticket: a comment already on the emergency's ticket about `ticket` is enough. A
/// failure to read or post is logged and does not change the refusal.
pub(crate) fn report_refusal(ctx: &Context, emergency: &Emergency, ticket: &TicketId) {
    if &emergency.ticket == ticket {
        return;
    }
    let marker = marker(ticket);
    let posted = match ctx.hub.ticket(&emergency.ticket) {
        Ok(detail) => detail
            .comments
            .iter()
            .flatten()
            .any(|comment| comment.text.contains(&marker)),
        Err(error) => {
            eprintln!(
                "ignite: the refused landing of {ticket} was not reported to {}: {error}",
                emergency.ticket
            );
            return;
        }
    };
    if posted {
        return;
    }
    let title = ctx.hub.ticket(ticket).map_or_else(
        |_| String::new(),
        |detail| format!(" ({})", detail.ticket.title),
    );
    let text = format!(
        "{marker}{title} by this emergency. If this change bears on the emergency, allow it with \
         `ignite emergency allow {ticket}`."
    );
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Comment {
            id: emergency.ticket.to_string(),
            text,
        }],
    };
    if let Err(error) = ctx.hub.batch(&request) {
        eprintln!(
            "ignite: the refused landing of {ticket} was not reported to {}: {error}",
            emergency.ticket
        );
    }
}
