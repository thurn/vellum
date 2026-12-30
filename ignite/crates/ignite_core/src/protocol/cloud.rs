//! Cloud workers: the routes a session in a cloud container calls on the hub's cloud listener,
//! the tokens that authorize them, and the private routes the launcher daemon calls.
//!
//! The cloud listener serves only the routes in [`CLOUD_ROUTES`], all under [`CLOUD_PREFIX`],
//! and answers 404 to everything else. Every route takes a bearer token of the scope its entry
//! names, except the two that take the launch code: [`ExchangeRequest`] and [`CloudSetupReport`]. A session gets its tokens by trading the one-time code its
//! prompt carries ([`CloudLaunch::code`]) at `POST /cloud/v1/exchange`:
//!
//! - the [`TokenScope::Work`] token searches, reads and comments on any ticket, tells any ticket's holder
//!   and files tickets, as a fleet worker does, sends its own ticket's saved work, claims, lands,
//!   releases and closes it, asks for delegated commands ([`crate::protocol::delegation`]), reads
//!   the fleet's result cache and check history, requests verification of a staging failure, sends
//!   its own commands' records, and when its ticket is a maintenance round reads the round's
//!   context and merges its notes into the playbook ([`crate::maintenance`]); it is revoked when
//!   the ticket lands, is released or closes, and 24 hours after it was minted at the latest;
//! - the [`TokenScope::Report`] token posts the transcript digest, usage, one whole transcript
//!   and terminal gate failures. It expires 2 hours after the work token ends.
//!
//! The launcher's own calls go to the private listener with its machine token: it registers each
//! session it starts ([`CloudSessionRegister`]) and keeps the id of the routine each model tier
//! starts sessions from in the hub setting [`routine_setting`].
//!
//! Sessions run with one of two providers ([`CloudProvider`]). Automatic dispatch starts only
//! Claude sessions; manual launch may name Codex to start a Codex Cloud thread via
//! `[pool.cloud.codex]`. The provider is kept on the ticket's cloud reservation, and the hub
//! refuses to mint a code for or register a session of any other provider.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ids::{CloudSessionId, Commit, Handle, TicketId, TreeId};
use crate::protocol::cli::TranscriptLine;
use crate::time::Timestamp;

/// Starts the id of a subagent's request in a [`CloudUsage`]. A subagent's transcript is not
/// part of the one the session uploads, so the ledger counts such a request even when a machine
/// has priced that upload.
pub const SUBAGENT_REQUEST_PREFIX: &str = "subagent:";

/// The path every cloud listener route starts with.
pub const CLOUD_PREFIX: &str = "/cloud/v1";

/// The largest body the cloud listener reads, except the transcript's and the exchange's.
pub const MAX_CLOUD_BODY: u64 = 8 * 1024 * 1024;

/// What a cloud token allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenScope {
    /// Reading and writing tickets as a fleet worker does, and claiming, landing, releasing and
    /// sending the work of the session's own ticket.
    Work,
    /// Posting the session's digest, usage, transcript and terminal gate failures.
    Report,
}

/// One route the cloud listener serves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CloudRoute {
    pub kind: CloudRouteKind,
    pub method: &'static str,
    /// The path after [`CLOUD_PREFIX`]. A part written `{name}` matches any one nonempty part.
    pub path: &'static str,
    /// The token the route takes; `None` for the exchange and the setup reports, which take the
    /// one-time code.
    pub scope: Option<TokenScope>,
}

// Declare route identities and their allowlist entries together so the hub can dispatch on
// a registered identity without spelling the HTTP method and path again.
macro_rules! cloud_routes {
    ($($kind:ident => ($method:literal, $path:literal, $scope:expr),)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum CloudRouteKind {
            $($kind,)*
        }

        /// Every route the cloud listener serves.
        pub const CLOUD_ROUTES: &[CloudRoute] = &[
            $(CloudRoute {
                kind: CloudRouteKind::$kind,
                method: $method,
                path: $path,
                scope: $scope,
            },)*
        ];
    };
}

cloud_routes! {
    // Trades an `ExchangeRequest` for an `ExchangeReply`.
    Exchange => ("POST", "/exchange", None),
    // A `CloudSetupReport`, from a container that has not traded its code yet.
    Setup => ("POST", "/setup", None),
    // The private `GET /tickets`, with its filters.
    ListTickets => ("GET", "/tickets", Some(TokenScope::Work)),
    // `ListTickets` under the name that a session started before that route existed still asks
    // for: a session keeps the `ignite` it started with for up to 24 hours.
    Descendants => ("GET", "/descendants", Some(TokenScope::Work)),
    Graph => ("GET", "/graph", Some(TokenScope::Work)),
    // What `ignite plan check` reads of the epic `?epic=<id>` names.
    Plan => ("GET", "/plan", Some(TokenScope::Work)),
    // `?search=<words>[&status=<status>][&limit=<n>]`: at most 20 tickets of any epic, each as
    // its ID, title, status, priority and labels.
    Search => ("GET", "/search", Some(TokenScope::Work)),
    // Any ticket, as a `TicketDetail` with its comments and attachments.
    Ticket => ("GET", "/tickets/{id}", Some(TokenScope::Work)),
    // A `CloudComment` on any ticket, answered as the private `POST /batch` answers.
    Comment => ("POST", "/comments", Some(TokenScope::Work)),
    AuditWork => ("POST", "/audit-work", Some(TokenScope::Work)),
    // The private `POST /batch`, except that a session takes no other ticket and ends its own
    // only through the routes below.
    ChangeTickets => ("POST", "/tickets", Some(TokenScope::Work)),
    // Reads the round's MaintenanceContext and records its theme and notes in metadata.
    MaintenanceContext => ("POST", "/maintenance/context", Some(TokenScope::Work)),
    // Merges the token's own round's notes into its playbook's notes, answered with
    // `MaintenanceApplied`.
    MaintenanceApply => ("POST", "/maintenance/apply", Some(TokenScope::Work)),
    // A `CloudTell`, an `ignite tell` from the session, answered with a `CloudTold`.
    Tell => ("POST", "/tells", Some(TokenScope::Work)),
    // The attachments of the ticket `?ticket=<id>` names (the token's own without it) and of
    // its ancestors, as a list of `Attachment`.
    Attachments => ("GET", "/attachments", Some(TokenScope::Work)),
    // Uploads an attachment to the ticket `?ticket=<id>` names, or to the token's own.
    UploadAttachment => ("POST", "/attachments", Some(TokenScope::Work)),
    // One attachment's file, from the nearest ticket in that chain that has that name.
    Attachment => ("GET", "/attachments/{name}", Some(TokenScope::Work)),
    // Git bundles in the body, answered with `BundleStored`: the ticket's saved work, and the commit
    // of its protected landing. The hub pushes them: a container may push no ref but a branch.
    Bundle => ("PUT", "/bundle", Some(TokenScope::Work)),
    ProtectedCommit => ("PUT", "/protected-commit", Some(TokenScope::Work)),
    // A `CloudClaim`: turns the cloud's reservation of the token's ticket into an assignment to
    // the session's machine, answered with the `TicketBrief`.
    Claim => ("POST", "/claim", Some(TokenScope::Work)),
    // A `Landed` for the token's ticket, machine and session, answered with `LandedReply`.
    Landed => ("POST", "/landed", Some(TokenScope::Work)),
    // A `CloudRelease`: gives the token's ticket back, with the work the last bundle saved.
    Release => ("POST", "/release", Some(TokenScope::Work)),
    // A `CloudClose`: closes the token's ticket with nothing to land, as `ignite close` does.
    Close => ("POST", "/close", Some(TokenScope::Work)),
    // A `CloudDigest`, answered with `TranscriptAppendReply`.
    Digest => ("POST", "/digest", Some(TokenScope::Report)),
    // A `CloudUsage`, answered with `UsageStored`.
    Usage => ("POST", "/usage", Some(TokenScope::Report)),
    // The session's whole transcript file in the body, once, answered with `TranscriptStored`.
    Transcript => ("PUT", "/transcript", Some(TokenScope::Report)),
    // A `DelegationRequest`: a command of `[pool.cloud.delegates]` for a fleet machine to run,
    // answered with `DelegationQueued` (see `protocol::delegation`).
    SubmitDelegation => ("POST", "/delegations", Some(TokenScope::Work)),
    // The result of one of the session's own delegated commands, once; 202 with a
    // `DelegationPending` until it has one.
    ReadDelegation => ("GET", "/delegations/{id}", Some(TokenScope::Work)),
    // A `LookupRequest`, answered with a `LookupReply` from the fleet's result cache, as the
    // private `POST /results/lookup` answers. The session only reads it: its own results stay in
    // the container, because the fleet does not trust what an unwatched container reports.
    LookupResults => ("POST", "/results/lookup", Some(TokenScope::Work)),
    // A gate reads only the regressions held by the work token's ticket.
    GateRegressions => ("GET", "/regressions/open", Some(TokenScope::Work)),
    RestoreRegressions => ("POST", "/regressions/restore", Some(TokenScope::Work)),
    // Moves a failing check to another ticket, or retires a deleted check's regression, as the
    // private routes do.
    MoveRegression => ("POST", "/regressions/move", Some(TokenScope::Work)),
    RetireRegression => ("POST", "/regressions/retire", Some(TokenScope::Work)),
    // A family's check history, as the private `GET /checks/stats` answers, by which the gate
    // scores the checks it may leave to tip verification.
    CheckStats => ("GET", "/checks/stats", Some(TokenScope::Work)),
    // Recent fix outcomes of one check or of the products, as the private
    // `GET /checks/fix-outcomes` answers.
    CheckFixOutcomes => ("GET", "/checks/fix-outcomes", Some(TokenScope::Work)),
    // A `RecordBatch` of the session's own commands, answered as the private `POST /records`
    // answers (`{"ids": [...]}`). Each record is stored under the session's machine,
    // `cloud-<session>`, its session and its ticket, whatever the body says.
    Records => ("POST", "/records", Some(TokenScope::Work)),
    // The emergency in force as an `EmergencyReply`, read by cloud landings before they push.
    Emergency => ("GET", "/emergency", Some(TokenScope::Work)),
    // A `LeaseOp` on the integration branch's lease for the token's own landing, answered as the
    // private `POST /leases/<name>` answers.
    StagingLease => ("POST", "/staging-lease", Some(TokenScope::Work)),
    // The same on `leases::RELEASE_QUEUE`, the queue of landings that change Ignite's source.
    ReleaseQueue => ("POST", "/release-queue", Some(TokenScope::Work)),
    // The current input restrictions only. Cloud sessions never join or select a candidate.
    CandidateRecovery => ("GET", "/candidate/recovery", Some(TokenScope::Work)),
    // A `CloudProgress` from an attached long verb of the session, answered with `{}`. The hub
    // keeps the latest on the work token, so it describes only the token's session and ticket.
    Progress => ("POST", "/progress", Some(TokenScope::Work)),
    // A `CloudGateFailure` for the report token's own ticket and session.
    GateFailure => ("POST", "/gate-failure", Some(TokenScope::Report)),
    // A `BaselineFailure` from the active landing, answered with a `BaselineResolution`.
    BaselineFailure => ("POST", "/baseline-failure", Some(TokenScope::Work)),
    // A `ComparisonRequest`, answered with a `ComparisonReply`.
    Comparisons => ("POST", "/comparisons", Some(TokenScope::Work)),
    // A `ProtectionRequest`, answered with a `ProtectionReply`.
    LandingProtection => ("POST", "/landing-protection", Some(TokenScope::Work)),
}

/// The route in [`CLOUD_ROUTES`] that `method` and the full request path `path` name.
pub fn cloud_route(method: &str, path: &str) -> Option<&'static CloudRoute> {
    let rest = path.strip_prefix(CLOUD_PREFIX)?;
    CLOUD_ROUTES
        .iter()
        .find(|route| route.method == method && template_matches(route.path, rest))
}

/// Whether `path` has the parts of `template`, where a `{name}` part matches one nonempty part.
fn template_matches(template: &str, path: &str) -> bool {
    let mut parts = path.split('/');
    template.split('/').all(|expected| {
        parts.next().is_some_and(|part| {
            if expected.starts_with('{') {
                !part.is_empty()
            } else {
                part == expected
            }
        })
    }) && parts.next().is_none()
}

/// The service a cloud session runs in. A request or a stored reservation that names none is
/// Claude's, as every one was before Codex was added.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CloudProvider {
    /// A Claude cloud session started from a routine, named `cse_<suffix>`.
    #[default]
    Claude,
    /// A native Codex Cloud thread in the saved environment `[pool.cloud.codex]` names, named
    /// by the thread's UUID.
    Codex,
}

impl CloudProvider {
    /// The provider's name, as a reservation's `provider` and a [`ProviderOffer`] hold it.
    ///
    /// [`ProviderOffer`]: crate::protocol::hub::ProviderOffer
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
        }
    }

    /// The provider a stored name means: none is Claude's, and an unknown name is `None`.
    pub fn named(name: Option<&str>) -> Option<Self> {
        match name {
            None | Some("claude") => Some(Self::Claude),
            Some("codex") => Some(Self::Codex),
            Some(_) => None,
        }
    }

    /// The provider whose shape `session` has.
    pub fn of(session: &CloudSessionId) -> Self {
        if session.is_codex_thread() {
            Self::Codex
        } else {
            Self::Claude
        }
    }

    /// Whether this is the default provider, which requests leave out.
    pub fn is_claude(&self) -> bool {
        *self == Self::Claude
    }
}

/// What the hub tells the launcher when it gives the cloud a ticket: everything the launcher puts
/// in the session's first prompt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudLaunch {
    pub ticket: TicketId,
    /// The model tier the session runs on, which chooses its routine.
    pub tier: String,
    /// The one-time code the session trades for its tokens, valid once and until
    /// `code_expires_at`.
    pub code: String,
    pub code_expires_at: Timestamp,
    /// The address of the hub's cloud listener, which the prompt names.
    pub listener: String,
    /// The provider the reservation was made for.
    #[serde(default, skip_serializing_if = "CloudProvider::is_claude")]
    pub provider: CloudProvider,
}

/// `POST /cloud/v1/exchange`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExchangeRequest {
    pub code: String,
}

/// The tokens a session works and reports with. The hub keeps only their SHA-256.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExchangeReply {
    pub session: CloudSessionId,
    pub ticket: TicketId,
    /// The ephemeral machine the session registers as, `cloud-<session>`.
    pub machine: String,
    pub work_token: String,
    pub work_expires_at: Timestamp,
    pub report_token: String,
    pub report_expires_at: Timestamp,
}

/// The folder a cloud session keeps its tokens in, readable only by its owner, unless
/// [`CLOUD_DIR_VARIABLE`] names another.
pub const CLOUD_DIR: &str = "/run/ignite-cloud";

/// The environment variable that names another folder than [`CLOUD_DIR`], as tests do.
pub const CLOUD_DIR_VARIABLE: &str = "IGNITE_CLOUD_DIR";

/// The file in the cloud folder that holds a [`CloudSessionFile`].
pub const SESSION_FILE: &str = "session.json";

/// What `ignite start <ticket> --cloud-code <code> --cloud-hub <address>` saves in the cloud
/// folder after the exchange, and what every later `ignite` command in the container reads: the
/// address of the hub's cloud listener and the session's tokens. While the file exists, `ignite`
/// sends its hub requests only to [`CLOUD_PREFIX`] routes there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSessionFile {
    /// The cloud listener's address, such as `https://hub.example:8444`, without
    /// [`CLOUD_PREFIX`].
    pub listener: String,
    pub tokens: ExchangeReply,
    /// The worker's own Claude Code transcript ID, by which `ignite turn-ended` tells the
    /// worker's stop from that of a Claude process it started. `None` in a session of another
    /// app, or one that an older `ignite` saved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcript: Option<String>,
}

impl CloudSessionFile {
    /// The address of the cloud route `path`, such as `/tickets/T1`.
    pub fn url(&self, path: &str) -> String {
        format!(
            "{}{CLOUD_PREFIX}{path}",
            self.listener.trim_end_matches('/')
        )
    }
}

/// `POST /cloud/v1/comments`: a comment on the ticket `id` names, or on the token's own ticket
/// when it names none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudComment {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub text: String,
}

/// `POST /cloud/v1/claim`: the tree the session works the token's ticket in. The ticket,
/// machine and session come from the token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudClaim {
    /// The session's self-reported executable version. Only for display in fleet status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executable_commit: Option<Commit>,
    pub tree: TreeId,
}

/// `POST /cloud/v1/progress`: an attached long verb of the session, such as `check` or `land`,
/// is still running. The verb sends one when it starts and one every [`PROGRESS_INTERVAL_S`]
/// while it runs; the hub stamps it with its own clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudProgress {
    /// The session's self-reported executable version. Only for display in fleet status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executable_commit: Option<Commit>,
    /// The verb, at most [`MAX_PROGRESS_VERB_BYTES`] of ASCII letters, digits and `-`.
    pub verb: String,
}

/// How often a running verb sends [`CloudProgress`]: often enough that a lost report or two
/// leaves the session well inside the launcher's 30 minutes of silence.
pub const PROGRESS_INTERVAL_S: f64 = 300.0;

/// The longest verb name a [`CloudProgress`] may carry.
pub const MAX_PROGRESS_VERB_BYTES: usize = 32;

impl CloudProgress {
    /// Whether the verb is a name the hub stores: nonempty, short, and only ASCII letters,
    /// digits and `-`.
    pub fn is_valid(&self) -> bool {
        is_short_name(&self.verb)
    }
}

fn is_short_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_PROGRESS_VERB_BYTES
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// The cloud daemon measures a landing, but its child closes the ticket before the daemon
/// can send its final records. The child saves this sample with the push and sends it in
/// `Landed`. The two timestamps use the same clock as the individual command records.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudGateSample {
    pub started: Timestamp,
    pub at: Timestamp,
    pub min_free_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub peak_memory_bytes: Option<u64>,
    /// None means the pack history was unavailable or too large to report.
    pub packs: Option<Vec<super::hub::PackTaken>>,
    #[serde(default)]
    pub ignite: String,
}

impl CloudGateSample {
    /// Keep the completion small even when a landing repeatedly refreshes build packs.
    pub const MAX_PACKS: usize = 32;

    pub const MAX_VERSION_BYTES: usize = 128;

    pub fn is_valid(&self) -> bool {
        self.at >= self.started
            && self.ignite.len() <= Self::MAX_VERSION_BYTES
            && self
                .peak_memory_bytes
                .is_none_or(|bytes| i64::try_from(bytes).is_ok())
            && self.packs.as_ref().is_none_or(|packs| {
                packs.len() <= Self::MAX_PACKS
                    && packs
                        .iter()
                        .all(|pack| pack.commit.parse::<Commit>().is_ok())
            })
    }
}

/// The process exit that the daemon observed before a cloud gate wrote its verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CloudGateExit {
    Code(i32),
    Signal(i32),
    Unknown,
}

impl std::fmt::Display for CloudGateExit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Code(code) => write!(f, "exit status {code}"),
            Self::Signal(signal) => write!(f, "signal {signal}"),
            Self::Unknown => f.write_str("exit status unavailable"),
        }
    }
}

/// The most bytes of stage or error text in a gate failure.
pub const MAX_GATE_EVIDENCE_BYTES: usize = 1024;

/// Whether the cloud daemon runs this gate in a supervised verb process.
pub fn is_cloud_gate(verb: &str) -> bool {
    matches!(verb, "check" | "land")
}

/// `POST /cloud/v1/gate-failure`: one gate that ended without writing its reply.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudGateFailure {
    pub handle: Handle,
    pub verb: String,
    pub exit: CloudGateExit,
    pub stage: String,
    pub error: String,
}

impl CloudGateFailure {
    pub fn is_valid(&self) -> bool {
        is_cloud_gate(&self.verb)
            && self.handle.as_str().len() <= 32
            && self
                .handle
                .as_str()
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && !self.stage.is_empty()
            && self.stage.len() <= MAX_GATE_EVIDENCE_BYTES
            && self.error.len() <= MAX_GATE_EVIDENCE_BYTES
    }

    pub fn verdict(&self) -> &'static str {
        match self.exit {
            CloudGateExit::Code(code) if code != 0 => "failed",
            _ => "interrupted",
        }
    }
}

/// `POST /cloud/v1/close`: closes the token's ticket, which needs no landing (an audit that
/// passed, a check that already passes, obsolete work), with `reason` as the closing note. The
/// body names the ticket so that a close of any other ticket is refused rather than applied to
/// the token's own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudClose {
    pub ticket: TicketId,
    pub reason: String,
    /// As in [`super::hub::Close::replaced_by`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaced_by: Option<Commit>,
}

/// `POST /cloud/v1/release`: why the session gives the token's ticket back, and what the ticket
/// needs, as in `Release`. The hub sets the saved work to the ref the last bundle was pushed to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudRelease {
    pub reason: String,
    #[serde(default)]
    pub needs: Option<String>,
    /// The paths the session's saved work changes since it forked from the integration branch,
    /// which the hub records with the saved branch (see [`super::hub::Release::files`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<String>,
    /// Why the ticket is given back, as in [`super::hub::Release::cause`]. The hub honours only
    /// the causes a session can find for itself (see `release_for_cloud` in the hub). A session
    /// built before causes were sent says nothing, which is read as
    /// [`ReleaseCause::GaveUp`](super::hub::ReleaseCause::GaveUp).
    #[serde(default)]
    pub cause: super::hub::ReleaseCause,
    /// `ignite release --hold-until`, as in [`super::hub::Release::hold`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<super::hub::ReleaseHold>,
    /// As in [`super::hub::Release::restoration_refused`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub restoration_refused: bool,
    /// The calibration that the container's installed tools do not match, when that is why
    /// preflight failed. Every container made from the same image reports the same text, so the
    /// hub stops sending the ticket to an account that repeats it. A setup failure that another
    /// container might not meet, such as a failed download, leaves this out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incompatible: Option<String>,
}

/// The body of a cloud route's failure. `retryable` is true only in a 503 that the hub sends when
/// its database was busy and the request may be sent again unchanged. The claim, whose repeat by
/// the same session answers the same brief, and the bundle, which answers it only before the
/// bundle is counted or pushed, are the routes a session sends again on it. Any other failure of
/// a bundle may have come after its push, so it is never a sign that nothing happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudFailure {
    pub error: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retryable: bool,
}

/// The status of a [`CloudFailure`] that is `retryable`.
pub const RETRYABLE_STATUS: u16 = 503;

/// The reply to `PUT /cloud/v1/bundle` and `PUT /cloud/v1/protected-commit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleStored {
    /// The ref the hub's machine pushed the work to.
    pub saved: String,
    pub bytes: u64,
}

/// `POST /cloud/v1/digest`: new lines of the session's transcript digest, each naming the
/// token's session.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudDigest {
    pub lines: Vec<TranscriptLine>,
    /// The model the session runs, when the transcript names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// `POST /cloud/v1/usage`: the token use of model requests the hub has not had yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudUsage {
    pub requests: Vec<RequestUsage>,
}

/// One model request's token use, as the session's transcript records it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestUsage {
    /// The request's id in the transcript, so a request posted twice is counted once.
    pub request: String,
    pub model: String,
    pub at: Timestamp,
    pub input_tokens: u64,
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_creation_input_tokens: u64,
    #[serde(default)]
    pub cache_read_input_tokens: u64,
}

/// The reply to `POST /cloud/v1/usage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageStored {
    /// Requests stored now; one the hub already had is not counted.
    pub stored: u32,
}

/// The reply to `PUT /cloud/v1/transcript`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptStored {
    pub bytes: u64,
}

/// `POST /cloud/sessions` on the private listener: the launcher's record of a session it
/// started for a ticket. The hub counts it against the cloud cap until its token is revoked.
pub const SESSIONS_ROUTE: &str = "/cloud/sessions";

/// The body of [`SESSIONS_ROUTE`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSessionRegister {
    pub ticket: TicketId,
    pub session: CloudSessionId,
    pub tier: String,
    /// The routine the session was started from.
    pub routine: String,
    pub started_at: Timestamp,
}

/// The reply to [`SESSIONS_ROUTE`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSessionRegistered {
    pub session: CloudSessionId,
    /// False when the ticket's reservation had already ended, so the launcher abandons the
    /// session instead of sending it the ticket.
    pub accepted: bool,
}

/// `POST /cloud/launches` on the private listener: the launcher turns a reservation the hub made
/// for the cloud into a [`CloudLaunch`], which mints the ticket's one-time code. Only the machine
/// `[pool.cloud] launcher` names may call it.
pub const LAUNCHES_ROUTE: &str = "/cloud/launches";

/// The body of [`LAUNCHES_ROUTE`]: the cloud's reservation of `ticket`, named by its code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudLaunchRequest {
    pub ticket: TicketId,
    /// The reservation's own code (`Reservation::code`), not the exchange code.
    pub reservation: String,
    /// The provider the launcher starts the session with, which must be the reservation's.
    #[serde(default, skip_serializing_if = "CloudProvider::is_claude")]
    pub provider: CloudProvider,
    /// The session already started for the ticket. A Codex launch names the native thread it
    /// prewarmed, which the hub binds the code to; a Claude launch starts its session after the
    /// code is minted and names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<CloudSessionId>,
}

/// `POST /cloud/sessions/started` on the private listener: the launcher reports when the
/// provider says a session's turn started, which the hub adds to the ticket's history. Only the
/// launcher may call it.
pub const STARTED_ROUTE: &str = "/cloud/sessions/started";

/// The body of [`STARTED_ROUTE`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSessionStart {
    pub ticket: TicketId,
    pub session: CloudSessionId,
    /// The provider's own time, never the time the launcher read it.
    pub started_at: Timestamp,
}

/// The reply to [`STARTED_ROUTE`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudSessionStartNoted {
    /// False when the ticket was never assigned to the session, or its start is already known.
    pub noted: bool,
}

/// The tier of a ticket that names none, in [`CloudLaunch::tier`] and in a [`routine_setting`].
/// Its sessions run the provider's default model.
pub const DEFAULT_TIER: &str = "default";

/// `POST /cloud/sessions/release` on the private listener: the launcher gives back a ticket it
/// launched a session for, whether the ticket is still only reserved for the cloud or claimed by
/// the session's machine `cloud-<session>`. Only the launcher may call it.
pub const RELEASE_ROUTE: &str = "/cloud/sessions/release";

/// `POST /fleet/cloud/launch` on the private listener: `ignite fleet cloud launch <ticket>`
/// reserves one named ticket for the cloud whatever the cloud policy says, so that a trial runs
/// on a chosen ticket before the cloud is turned on. The launcher's next round turns the
/// reservation into a session as it does one from dispatch. Only the operator, an incident
/// commander or a justiciar may call it.
pub const MANUAL_LAUNCH_ROUTE: &str = "/fleet/cloud/launch";

/// The body of [`MANUAL_LAUNCH_ROUTE`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudManualLaunch {
    pub ticket: TicketId,
    /// The provider to start the session with. The hub answers 503 for Codex when
    /// `[pool.cloud.codex]` is missing or names a client this Ignite cannot drive.
    #[serde(default, skip_serializing_if = "CloudProvider::is_claude")]
    pub provider: CloudProvider,
}

/// The reply to [`MANUAL_LAUNCH_ROUTE`]: the ticket reserved for the cloud, when the
/// reservation lapses if no session has claimed it, and why it is waiting behind the session cap
/// if the cap is full.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudManualLaunched {
    pub ticket: TicketId,
    pub expires_at: Timestamp,
    #[serde(default, skip_serializing_if = "CloudProvider::is_claude")]
    pub provider: CloudProvider,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting: Option<CloudLaunchWait>,
}

/// Why a manual cloud launch is waiting behind the session cap instead of starting now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudLaunchWait {
    /// 1-based place in the manual launch queue.
    pub position: u32,
    /// The open sessions holding the cap, oldest first.
    pub holding: Vec<OpenCloudSession>,
}

/// Formats the sessions holding the cloud cap for display in replies and ticket comments.
pub fn format_holding_sessions(holding: &[OpenCloudSession]) -> String {
    holding
        .iter()
        .map(|session| match &session.session {
            Some(id) => format!("{} ({id})", session.ticket),
            None => format!("{} (starting)", session.ticket),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// `GET` or `PUT /cloud/routines/<tier>` on the private listener: the [`CloudRoutine`] stored in
/// [`routine_setting`] for the tier. `GET` answers 404 when there is none.
pub const ROUTINES_ROUTE: &str = "/cloud/routines/";

/// The prefix of the hub settings that hold each tier's routine.
pub const ROUTINE_SETTING_PREFIX: &str = "cloud.routines.";

/// The hub setting that holds the routine sessions of `tier` start from, `cloud.routines.<tier>`.
pub fn routine_setting(tier: &str) -> String {
    format!("{ROUTINE_SETTING_PREFIX}{tier}")
}

/// The value of a [`routine_setting`]: a routine the launcher created, which is created again
/// when it is missing or refused, or when its model is not the tier's model now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudRoutine {
    pub id: String,
    pub created_at: Timestamp,
    /// The model in the routine's `session_context`, which every session it starts runs: a
    /// run's own body cannot change it. `None` for a routine stored before the model was kept,
    /// whose model is unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The branch the routine's sessions clone (`[repository] staging`). The clone holds the
    /// hooks and the container setup a session starts with, so a routine that clones another
    /// branch, such as the default branch that lags behind, starts sessions with old ones.
    /// `None` for a routine stored before the branch was kept, which cloned the default branch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
}

/// The address where a person can read a cloud session. A Claude session is on claude.ai, whose
/// page names it `session_<suffix>` where the API names it `cse_<suffix>`, as `claude -p --cloud`
/// prints it. A native Codex Cloud thread is on chatgpt.com under its own UUID.
pub fn session_url(session: &str) -> String {
    if CloudSessionId::new(session).is_ok_and(|id| id.is_codex_thread()) {
        return format!("https://chatgpt.com/codex/tasks/{session}");
    }
    let suffix = session.strip_prefix("cse_").unwrap_or(session);
    format!("https://claude.ai/code/session_{suffix}")
}

#[path = "cloud_open.rs"]
mod open;
pub use open::{
    CloudSessionRelease, CloudSessionReleased, CloudSetupReport, OpenCloudSession, SetupState,
};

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

#[cfg(test)]
#[path = "cloud_tests.rs"]
mod tests;
