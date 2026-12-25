//! The cloud sessions open now, and which of them are working or still starting.

use serde::{Deserialize, Serialize};

use super::{CloudProvider, CloudStatus};
use crate::ids::{Commit, TicketId};
use crate::time::Timestamp;

/// A cloud session counted against the cap: reserved for the cloud and not yet launched, or
/// in progress on a cloud machine (`cloud-<session>`), which the hub claims for the session when
/// it launches.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenCloudSession {
    /// The session's self-reported executable version. Only for display in fleet status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executable_commit: Option<Commit>,
    pub ticket: TicketId,
    /// The account, a provider name, that the session runs in. `None` from a hub that does not
    /// report it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The cloud service running this session; defaults to Claude for older payloads.
    #[serde(default, skip_serializing_if = "CloudProvider::is_claude")]
    pub provider: CloudProvider,
    /// The cloud session, once it has claimed the ticket itself with `ignite start`; `None` while
    /// the ticket is only reserved, or held for a session that is still starting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// When the ticket was reserved, or claimed for its session at the launch.
    pub since: Timestamp,
    /// When the session traded its one-time code, the first thing `ignite start` does in its
    /// container. `None` until then, and from a hub that does not report it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contacted_at: Option<Timestamp>,
    /// When the session last posted a line of its transcript.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_post: Option<Timestamp>,
    /// When an attached long verb of the session last reported progress
    /// (`POST /cloud/v1/progress`), by the hub's clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_progress: Option<Timestamp>,
}

impl CloudStatus {
    /// How many of `provider`'s open sessions are working, and how many are still starting.
    pub fn counts(&self, provider: CloudProvider) -> (usize, usize) {
        let open = self.sessions.iter().filter(|s| s.provider == provider);
        let (working, starting): (Vec<_>, Vec<_>) = open.partition(|s| s.is_working());
        (working.len(), starting.len())
    }

    /// The working and starting sessions of the Claude account `account`.
    pub fn account_counts(&self, account: &str) -> (usize, usize) {
        let open = self.sessions.iter().filter(|s| {
            s.provider == CloudProvider::Claude && s.account.as_deref() == Some(account)
        });
        let (working, starting): (Vec<_>, Vec<_>) = open.partition(|s| s.is_working());
        (working.len(), starting.len())
    }
}

impl OpenCloudSession {
    /// Whether the session has run its first command in its container. Until then it is only
    /// starting: it may still be waiting for the provider to give it a container.
    pub fn is_working(&self) -> bool {
        self.session.is_some() || self.contacted_at.is_some()
    }
}
