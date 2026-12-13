//! Tree selection for a new ticket, before the hub confirms the claim.
use ignite_core::{ids::TicketId, time::Timestamp};
#[derive(Default, Clone)]
pub struct BuildChoice {
    pub compiles: bool,
    pub files: Vec<String>,
    pub warm: Vec<String>,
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
            warm: detail.map(|d| d.warm_products.clone()).unwrap_or_default(),
        }
    }
}
