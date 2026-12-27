//! A session's request for a justiciar, which the hub answers with the open justiciar tickets
//! when the session has not yet said whether one of them is about the same emergency.

use serde::{Deserialize, Serialize};

use super::JusticiarReport;
use crate::ids::TicketId;

/// `POST /justiciar` from `ignite justiciar`: a [`JusticiarReport`] and what the session said
/// about the justiciar tickets that are already open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JusticiarRequest {
    #[serde(flatten)]
    pub report: JusticiarReport,
    /// `None` files at once: a daemon's own report, whose subject names the fault, or a request
    /// saved while the hub was down, whose session is no longer waiting for an answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing: Option<ExistingJusticiar>,
}

/// What a session said about the open justiciar tickets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExistingJusticiar {
    /// Nothing yet: file only when no justiciar ticket is open that could be the same.
    Ask,
    /// None of them is the same emergency.
    New,
    /// This one is, so the request becomes a comment on it.
    Same { ticket: TicketId },
}

/// The reply to a [`JusticiarRequest`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JusticiarAnswer {
    /// The ticket that holds the request, or `None` when nothing was written.
    #[serde(default)]
    pub ticket: Option<TicketId>,
    /// Whether `ticket` was already open and the request was added to it.
    #[serde(default)]
    pub joined: bool,
    /// When nothing was written, the open tickets the session has to choose from.
    #[serde(default)]
    pub open: Vec<OpenJusticiar>,
}

/// An open justiciar ticket that may be about the same emergency as a request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenJusticiar {
    pub ticket: TicketId,
    pub title: String,
}
