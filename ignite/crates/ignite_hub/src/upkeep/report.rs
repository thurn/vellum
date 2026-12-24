//! What a pass of hub upkeep reports.

use std::path::PathBuf;

use super::reclaim;
#[allow(unused_imports, reason = "the documentation links")]
use super::{action_schedule, adopt_version, clearing, freeze, verifications};

/// What one pass did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpkeepReport {
    pub lapsed_reservations: u32,
    /// Tickets whose claim the hub released: their machine went offline, no Ignite session or
    /// machine held them, or their session stopped or went idle and its daemon did not release
    /// them when asked.
    pub released_claims: Vec<String>,
    /// Lapsed claims closed as landed after their commits were found on `staging`.
    pub landed_claims: Vec<String>,
    /// Tickets created or commented on.
    pub tickets_filed: Vec<String>,
    pub regressions_fixed: Vec<String>,
    /// Tickets closed because the fault they report cleared ([`clearing`]) or the
    /// landing that waited for them closed ([`verifications`]).
    pub tickets_closed: Vec<String>,
    pub checks_switched_off: Vec<String>,
    /// Checks restored after they were switched off by imported flake verdicts.
    pub checks_restored: Vec<String>,
    /// Efficiency rows deleted for being older than any reader needs.
    pub metrics_deleted: usize,
    /// `Some(true)` when this pass froze landings because `master` fell far behind, and
    /// `Some(false)` when it ended the freeze because `master` caught up ([`freeze`]).
    pub landings_frozen: Option<bool>,
    /// Tickets whose attachment files were removed.
    pub attachments_removed: Vec<String>,
    /// Build artifacts and abandoned uploads deleted ([`crate::artifacts::ArtifactFiles::tidy`]).
    pub artifacts_deleted: Vec<String>,
    /// Runs of scheduled dashboard actions requested ([`action_schedule`]).
    pub actions_requested: Vec<i64>,
    /// The version the hub took on from [`adopt_version::FILE`] on this pass.
    pub adopted_version: Option<String>,
    pub snapshot: Option<PathBuf>,
    pub export: Option<PathBuf>,
    /// What this pass freed because the volume was too full for a snapshot ([`reclaim`]).
    pub reclaimed: Option<reclaim::Reclaimed>,
}
