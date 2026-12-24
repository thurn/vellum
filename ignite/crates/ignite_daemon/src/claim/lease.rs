//! Tree selection for a new ticket, before the hub confirms the claim.
use super::{ClaimRequest, Context, Target, lock};
use ignite_core::{
    ids::{SessionId, TicketId},
    time::Timestamp,
};
#[derive(Default, Clone)]
pub struct BuildChoice {
    pub compiles: bool,
    pub files: Vec<String>,
    /// The check families the ticket repairs, as dispatch reads them from its labels and
    /// metadata.
    pub families: Vec<String>,
    pub warm: Vec<String>,
    /// Whether the ticket is a request to verify a staging failure.
    pub verifies_staging: bool,
}

/// The prefix of [`adhoc_branch_name`].
const PLACEHOLDER_PREFIX: &str = "adhoc";

/// Whether `ticket` is an ad hoc placeholder from [`adhoc_branch_name`], not a ticket the hub
/// filed.
pub(super) fn is_placeholder(ticket: &TicketId) -> bool {
    ticket
        .as_str()
        .strip_prefix(PLACEHOLDER_PREFIX)
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

/// The branch name for an ad hoc ticket's tree before the hub has numbered the ticket.
pub(super) fn adhoc_branch_name(now: Timestamp) -> TicketId {
    let digits: String = now
        .to_string()
        .chars()
        .filter(char::is_ascii_digit)
        .collect();
    TicketId::new(format!("{PLACEHOLDER_PREFIX}{digits}"))
        .unwrap_or_else(|_| unreachable!("letters and digits"))
}

impl BuildChoice {
    pub(super) fn for_ticket(
        detail: Option<&ignite_core::protocol::tickets::TicketDetail>,
        compiles: bool,
    ) -> Self {
        Self {
            compiles,
            files: detail
                .map(|d| super::brief::named_files(&d.ticket))
                .unwrap_or_default(),
            families: detail
                .map(|d| {
                    ignite_hub::routes::dispatch::explicit_check_families(&d.ticket)
                        .into_iter()
                        .collect()
                })
                .unwrap_or_default(),
            warm: detail.map(|d| d.warm_products.clone()).unwrap_or_default(),
            verifies_staging: detail
                .is_some_and(|d| ignite_hub::routes::checks::verifies_staging(&d.ticket)),
        }
    }
}

impl super::Claims {
    fn keep_claim(
        &self,
        tree: &ignite_core::ids::TreeId,
        session: &ignite_core::ids::SessionId,
        ticket: &TicketId,
        brief: &ignite_core::protocol::hub::TicketBrief,
    ) -> ignite_core::traits::Result<()> {
        use crate::trees::continuation;
        let db = super::lock(&self.db);
        if let Some(target) = &brief.repair_target {
            continuation::claim_repair(&db, tree, session, ticket, target)
        } else if !brief.companions.is_empty() {
            continuation::claim_bundle(&db, tree, session, ticket)
        } else {
            continuation::finish_claim(&db, tree, session, ticket)
        }
    }
}

pub(super) fn stack_brief(
    ctx: &crate::server::Context,
    held: &super::Held,
    claims: &super::Claims,
) -> ignite_core::protocol::client::Reply {
    use crate::trees::continuation::{self, Phase};
    use ignite_core::protocol::client::{Exit, Reply};
    let Ok(Some(state)) = continuation::load(&super::lock(&claims.db), &held.tree).map(|l| l.stack)
    else {
        return Reply::text(Exit::Conflict, "No matching stack in this lease");
    };
    match state.phase {
        Phase::Running => {
            let Ok(detail) = ctx.hub.ticket(&state.child) else {
                return Reply::text(Exit::Conflict, "Cannot read the successor ticket");
            };
            let text = format!(
                "stacked  {} on {} at {}\n{}\n{}\n{}\nRun focused tests here. Wait for the parent before landing this branch.",
                detail.ticket.id,
                state.child_branch,
                state.request.commit,
                detail.ticket.title,
                detail.ticket.body,
                detail.ticket.acceptance
            );
            Reply {
                text,
                json: Some(
                    serde_json::json!({"ticket":detail.ticket,"branch":state.child_branch,"parent":state.request.parent}),
                ),
                exit: Exit::Success,
                handle: None,
            }
        }
        Phase::Starting => Reply::text(
            Exit::Conflict,
            "The branch is being prepared. Run ignite brief again before editing.",
        ),
        Phase::Paused => Reply::text(
            Exit::Conflict,
            "The parent failed. Commit any edits on this local branch and run ignite sync to resume its parent.",
        ),
        Phase::Repair => claims.brief_reply(held, &ctx.config.repository.staging),
        Phase::Ready => Reply::text(Exit::Conflict, "Run ignite sync to complete the handoff."),
    }
}

pub(super) fn may_bundle(
    claim: &ClaimRequest,
    detail: Option<&ignite_core::protocol::tickets::TicketDetail>,
) -> bool {
    (matches!(claim.target, Target::Ticket { code: Some(_), .. }) && claim.session.is_cli())
        || detail.is_some_and(|d| !d.bundle.is_empty())
}

impl super::Claims {
    pub(super) fn guard_claim(
        &self,
        req: &ClaimRequest,
        ticket: &TicketId,
    ) -> ignite_core::traits::Result<()> {
        crate::trees::continuation::guard(&lock(&self.db), &req.tree, &req.session, ticket)
    }
    /// Retry a claim that survived a restart. Replaying the reservation restores its original roster.
    pub(super) fn claim_restored(
        &self,
        ctx: &Context,
        target: &Target,
        id: &TicketId,
        session: &SessionId,
    ) {
        self.forget_released();
        let restored = {
            let state = lock(&self.state);
            state
                .held
                .values()
                .find(|h| {
                    &h.ticket == id
                        && &h.session == session
                        && h.brief.is_none()
                        && (!h.branch.starts_with("stack:") || h.branch.starts_with("stack:claim:"))
                })
                .map(|h| h.tree.clone())
        };
        let Some(tree) = restored else {
            return;
        };
        let claim = ClaimRequest {
            target: target.clone(),
            machine: ctx.machine.clone(),
            session: session.clone(),
            tree: tree.clone(),
        };
        match self.desk.claim(&claim) {
            Ok(brief) => {
                if let Err(e) = self.keep_claim(&tree, session, id, &brief) {
                    eprintln!("ignite could not restore this claim. {e}");
                    return;
                }
                self.forget_released();
                if let Some(held) = lock(&self.state).held.get_mut(&tree) {
                    held.brief = Some(brief);
                }
            }
            Err(error) => eprintln!("ignite: cannot claim {id} for the tree {tree}: {error}"),
        }
    }
}

impl super::Claims {
    pub(super) fn confirm_lease(
        &self,
        claim: &ClaimRequest,
        lease_id: &TicketId,
        detail: Option<&ignite_core::protocol::tickets::TicketDetail>,
        pid: Option<u32>,
    ) -> Result<ignite_core::protocol::hub::TicketBrief, Box<ignite_core::protocol::client::Reply>>
    {
        use std::fmt::Write;
        let guarded =
            may_bundle(claim, detail) || detail.is_some_and(|d| !d.repair_target.ordinary());
        if guarded && let Err(error) = self.guard_claim(claim, lease_id) {
            let _ = self.reset_tree(&claim.tree, pid);
            return Err(Box::new(super::failure(
                &error,
                "cannot protect this reservation",
            )));
        }
        let brief = match self.desk.claim(claim) {
            Ok(brief) => brief,
            Err(error) => {
                // The tree is freed without the hub or the network: only a local failure of the
                // reset leaves it leased, and then the tick retries it.
                let reset = self.reset_tree(&claim.tree, pid);
                let mut reply = super::failure(&error, "claim refused");
                if let Err(reset) = reset {
                    let _ = write!(reply.text, "\nreset    {} failed: {reset}", claim.tree);
                }
                return Err(Box::new(reply));
            }
        };
        // An ad hoc ticket's tree was leased under a placeholder; it takes the number the hub
        // gave the ticket, so that landing it records and closes that ticket.
        if &brief.ticket.id != lease_id
            && let Err(error) = self.trees.set_ticket(&claim.tree, &brief.ticket.id)
        {
            eprintln!(
                "ignite: {} keeps the name {lease_id}, not {}: {error}",
                claim.tree, brief.ticket.id
            );
        }
        if (guarded || !brief.companions.is_empty() || brief.repair_target.is_some())
            && let Err(error) =
                self.keep_claim(&claim.tree, &claim.session, &brief.ticket.id, &brief)
        {
            return Err(Box::new(super::failure(
                &error,
                "cannot preserve the claim in this tree",
            )));
        }
        Ok(brief)
    }
}
