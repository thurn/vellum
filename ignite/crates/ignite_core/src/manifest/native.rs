//! A declaration has no effect until both candidate verification and the
//! gate policy are enabled. Turning either off restores the old coverage.

use super::{Family, Kind};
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
    pub fn scheduled(&self, config: &Config) -> bool {
        config.gate.zero_extra_builds
            && config.effective_candidate().is_some()
            && self.kind == Kind::Regression
            && self.native_tier == NativeTier::Scheduled
    }
}

pub(super) fn validate(family: &Family) -> Result<(), (String, String)> {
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
    Ok(())
}
