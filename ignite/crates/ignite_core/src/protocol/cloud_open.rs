//! The cloud sessions open now, and which of them are working or still starting.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::CloudProvider;
use crate::ids::{CloudSessionId, Commit, TicketId};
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
    /// When the session last posted: a line of its transcript, or a comment of its own on the
    /// ticket since it claimed it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_post: Option<Timestamp>,
    /// When an attached long verb of the session last reported progress
    /// (`POST /cloud/v1/progress`), by the hub's clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_progress: Option<Timestamp>,
    /// The verb or checkout stage that sent the latest progress report or, before the session
    /// sent one, the latest step its container's setup reported ([`CloudSetupReport::label`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress_verb: Option<String>,
}

/// The cloud's part of `GET /fleet`, for `ignite fleet` and the Fleet page: the sessions open
/// now, the latest reason dispatch gave for starting none, and how often cloud work turned out
/// to need something the cloud lacks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CloudStatus {
    pub sessions: Vec<OpenCloudSession>,
    /// The Claude accounts and each one's own session cap, listed only when
    /// `[pool.cloud.accounts]` adds one to the first.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub accounts: BTreeMap<String, Option<u32>>,
    /// Manual cloud launches waiting behind the session cap or for the launcher's next round.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waiting: Vec<WaitingCloudLaunch>,
    /// The latest answer to a cloud ask that started no session, and when it was given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal: Option<(Timestamp, String)>,
    pub misroutes: Misroutes,
}

/// A manual cloud launch waiting for a session slot or the launcher's next round.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingCloudLaunch {
    pub ticket: TicketId,
    #[serde(default, skip_serializing_if = "CloudProvider::is_claude")]
    pub provider: CloudProvider,
    pub since: Timestamp,
    pub expires_at: Timestamp,
}

/// Over the last [`MISROUTE_DAYS`] days: the tickets cloud sessions claimed, and the releases by
/// cloud sessions that added a `needs:` label because the ticket needed a capability the cloud
/// lacks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Misroutes {
    pub claims: u32,
    pub releases: u32,
}

/// The days [`Misroutes`] counts over.
pub const MISROUTE_DAYS: u32 = 7;

impl Misroutes {
    /// Releases with a `needs:` label per 100 claims, or `None` before any claim.
    pub fn per_hundred(self) -> Option<f64> {
        (self.claims > 0).then(|| f64::from(self.releases) * 100.0 / f64::from(self.claims))
    }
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

/// What happened to a setup step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SetupState {
    Completed,
    Retrying,
    Failed,
}

/// `POST /cloud/v1/setup`: how far a container's setup got. It is sent before the session trades
/// its code, so it carries the code in place of a token. It neither trades nor extends the code,
/// and it is not the worker's first contact.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSetupReport {
    pub code: String,
    /// The step, a short name under the rules of [`super::CloudProgress::verb`].
    pub step: String,
    pub state: SetupState,
    /// Seconds since the setup began, by the container's clock.
    pub seconds: u32,
    /// Which attempt a retry starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attempt: Option<u32>,
}

impl CloudSetupReport {
    /// Whether the step is a name the hub stores.
    pub fn is_valid(&self) -> bool {
        super::is_short_name(&self.step)
    }

    /// The report as fleet status shows it, such as `setup completed build-tools after 70 s`.
    pub fn label(&self) -> String {
        let Self { step, seconds, .. } = self;
        match (self.state, self.attempt) {
            (SetupState::Completed, _) => format!("setup completed {step} after {seconds} s"),
            (SetupState::Failed, _) => format!("setup failed at {step} after {seconds} s"),
            (SetupState::Retrying, Some(attempt)) => {
                format!("setup retrying {step}, attempt {attempt}, after {seconds} s")
            }
            (SetupState::Retrying, None) => format!("setup retrying {step} after {seconds} s"),
        }
    }
}

/// The body of [`super::RELEASE_ROUTE`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSessionRelease {
    pub ticket: TicketId,
    /// The session started for the ticket; `None` when the launch produced none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<CloudSessionId>,
    /// Drop only the reservation for the named launch. A session that already claimed the
    /// ticket keeps it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reservation_only: bool,
    /// The status on which a timeout or failed Codex turn release was based. The hub checks
    /// the claim and any new activity before releasing it. Absent for older launchers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed: Option<OpenCloudSession>,
    /// Why, which becomes the release's note on the ticket.
    pub reason: String,
    /// The ticket's saved-work ref as the launcher's `ignite.toml` names it, such as
    /// `refs/ignite/tickets/T1`. A session sends its committed work there as it goes (after each
    /// `ignite check` and each refused landing), so when the session's work token pushed a
    /// bundle the hub records this ref as the ticket's saved work and names it in the note, and
    /// the next worker resumes from it. `None` from a launcher that predates it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved: Option<String>,
}

/// The reply to [`super::RELEASE_ROUTE`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSessionReleased {
    /// False if the hold ended, changed hands or showed new activity since it was observed.
    pub released: bool,
}
