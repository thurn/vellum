//! A declaration has no effect until both candidate verification and the
//! gate policy are enabled. Turning either off restores the old coverage.

use super::{Adapter, Family, Kind, Stage};
use crate::config::Config;
use serde::{Deserialize, Serialize};
use std::num::NonZeroU16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NativeTier {
    #[default]
    Candidate,
    Scheduled,
}

impl NativeTier {
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub(super) fn candidate(&self) -> bool {
        *self == Self::Candidate
    }
}

pub(super) fn interval() -> NonZeroU16 {
    NonZeroU16::new(6).unwrap()
}

#[allow(clippy::trivially_copy_pass_by_ref)]
pub(super) fn ordinary(hours: &NonZeroU16) -> bool {
    *hours == interval()
}

impl Family {
    /// A train automatically verifies deterministic gate and candidate families.
    /// A scheduled family contributes only explicitly required witnesses.
    pub fn train_required(&self) -> bool {
        self.kind == Kind::Regression
            && matches!(self.stage, Stage::Gate | Stage::Candidate | Stage::Tip)
            && self.native_tier != NativeTier::Scheduled
    }

    /// Whether the family's `stage` leaves its checks to the sweep after `master` moves. True
    /// both for a manifest as written and for one [`Manifest::select_stage`] resolved.
    ///
    /// [`Manifest::select_stage`]: super::Manifest::select_stage
    pub fn after_master(&self) -> bool {
        self.stage.legacy() == Stage::AfterMaster
    }

    pub fn scheduled(&self, config: &Config) -> bool {
        config.gate.zero_extra_builds
            && config.effective_candidate().is_some()
            && (self.kind == Kind::Regression || config.family_shares())
            && self.native_tier == NativeTier::Scheduled
    }
}

pub(super) fn validate(family: &Family) -> Result<(), (String, String)> {
    let exploration =
        family.kind == Kind::Exploration && family.native_tier == NativeTier::Scheduled;
    if exploration
        && (family.adapter != Adapter::Jsonl
            || !matches!(family.stage, Stage::Nightly | Stage::AfterMaster)
            || family.schedule_hours.get() != 24)
    {
        return Err((
            "native_tier".into(),
            "a scheduled exploration requires a nightly JSONL inventory and schedule_hours = 24"
                .into(),
        ));
    }
    if family.schedule_commit && !exploration {
        return Err((
            "schedule_commit".into(),
            "requires a scheduled exploration".into(),
        ));
    }
    if family.schedule_cloud
        && (family.native_tier != NativeTier::Scheduled
            || family.kind != Kind::Regression
            || !family.platforms.is_any()
            || family.schedule_hours.get() != 24)
    {
        return Err((
            "schedule_cloud".into(),
            "requires a scheduled portable 24-hour regression suite".into(),
        ));
    }
    if family.schedule_reserved
        && (family.native_tier != NativeTier::Scheduled || family.schedule_cloud)
    {
        return Err((
            "schedule_reserved".into(),
            "requires a scheduled suite that runs on a canonical host".into(),
        ));
    }
    Ok(())
}
