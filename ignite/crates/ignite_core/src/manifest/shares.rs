//! Per-family CPU shares are exact thousandths of a minute. This keeps
//! decimal sums at the stage ceiling independent of manifest iteration order.
use super::{Family, Kind, Manifest, NativeTier, Stage};
use crate::config::Config;
use crate::protocol::hub::RunStage;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct CpuMinutes(u32);

impl TryFrom<f64> for CpuMinutes {
    type Error = &'static str;

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn try_from(minutes: f64) -> Result<Self, Self::Error> {
        let scaled = minutes * 1000.;
        if !(1.0..=f64::from(u32::MAX)).contains(&scaled) || (scaled - scaled.round()).abs() > 1e-7
        {
            return Err(
                "cpu_minutes must be positive and finite with at most three decimal places",
            );
        }
        Ok(Self(scaled.round() as u32))
    }
}

impl From<CpuMinutes> for f64 {
    fn from(m: CpuMinutes) -> Self {
        Self::from(m.0) / 1000.
    }
}

impl CpuMinutes {
    pub fn seconds(self) -> f64 {
        f64::from(self) * 60.0
    }
}

/// A family's `severity`: a positive multiplier of its checks' values with at most three
/// decimal places, held in thousandths so that `Family` stays `Eq`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct Severity(u32);

impl TryFrom<f64> for Severity {
    type Error = &'static str;

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn try_from(weight: f64) -> Result<Self, Self::Error> {
        let scaled = weight * 1000.;
        if !(1.0..=f64::from(u32::MAX)).contains(&scaled) || (scaled - scaled.round()).abs() > 1e-7
        {
            return Err("severity must be positive and finite with at most three decimal places");
        }
        Ok(Self(scaled.round() as u32))
    }
}

impl From<Severity> for f64 {
    fn from(s: Severity) -> Self {
        Self::from(s.0) / 1000.
    }
}

impl Severity {
    /// The multiplier a family declares, or 1 when it declares none.
    pub fn of(declared: Option<Self>) -> f64 {
        declared.map_or(1., f64::from)
    }
}

pub(super) fn validate(f: &Family) -> Result<(), (String, String)> {
    if f.legacy_stage
        .is_some_and(|stage| !matches!(stage, Stage::Gate | Stage::Tip | Stage::AfterMaster))
    {
        return Err((
            "legacy_stage".into(),
            "choose gate, tip or after-master".into(),
        ));
    }
    if f.schedule_cloud && f.cpu_minutes.is_some_and(|m| m.0 % 1000 != 0) {
        return Err((
            "cpu_minutes".into(),
            "a cloud matrix reserves whole minutes".into(),
        ));
    }
    if f.stage == Stage::Author && (f.builds || f.always || f.native_tier == NativeTier::Scheduled)
    {
        return Err((
            "stage".into(),
            "author-only checks cannot be automatic obligations".into(),
        ));
    }
    Ok(())
}

impl Stage {
    /// Retain old stage spellings in effective declarations and their serialized payloads.
    #[must_use]
    pub fn legacy(self) -> Self {
        match self {
            Self::Candidate => Self::Tip,
            Self::Nightly => Self::AfterMaster,
            Self::Author => Self::Gate,
            other => other,
        }
    }
}

impl Manifest {
    /// Validate the raw rollout, including dormant declarations and every matrix.
    pub fn share_errors(&self, config: &Config) -> Vec<String> {
        let mut errors = Vec::new();
        let mut totals = [0_u64; 3];
        for (name, d) in &self.families {
            let f = &d.family;
            let stage = match f.stage {
                Stage::Author => continue,
                Stage::Gate => 0,
                Stage::Candidate | Stage::Tip => 1,
                Stage::Nightly | Stage::AfterMaster => 2,
            };
            if let Some(minutes) = f.cpu_minutes {
                totals[stage] += u64::from(minutes.0);
                if (f.native_tier == NativeTier::Scheduled || f.kind == Kind::Exploration)
                    && stage != 2
                {
                    errors.push(format!("family {name} requires a nightly CPU share"));
                }
            } else if config.gate.family_shares
                || f.family_shares_only
                || matches!(f.stage, Stage::Candidate | Stage::Nightly)
            {
                errors.push(format!("family {name} needs a positive cpu_minutes share"));
            }
        }
        #[allow(clippy::cast_precision_loss)]
        let limits = [
            ("gate", config.gate.total_cpu_minutes.min(12) as f64),
            (
                "candidate",
                config.candidate.budget_cpu_minutes.min(180) as f64,
            ),
            (
                "nightly",
                if config.audits.nightly_cloud_cpu_hours > 0.0 {
                    (config.audits.nightly_cloud_cpu_hours * 60.).min(3600.)
                } else {
                    3600.
                },
            ),
        ];
        for (sum, (name, limit)) in totals.into_iter().zip(limits) {
            #[allow(clippy::cast_precision_loss)]
            let minutes = sum as f64 / 1000.0;
            if minutes > limit {
                errors.push(format!(
                    "{name} shares total {minutes} CPU minutes, above the stage budget of {limit}"
                ));
            }
        }
        errors
    }

    pub fn cloud_minutes(&self, config: &Config) -> BTreeMap<String, u32> {
        self.families
            .iter()
            .filter_map(|(name, d)| {
                let f = &d.family;
                (config.family_shares() && f.scheduled(config) && f.schedule_cloud)
                    .then_some((name.clone(), f.cpu_minutes?.0 / 1000))
            })
            .collect()
    }

    /// Apply to a fresh copy before dispatch, hashing and listing. The resolved
    /// adapter command distinguishes stage-specific listings and result keys.
    pub fn select_stage(&mut self, config: &Config, stage: RunStage) {
        self.apply_gate_policy(config.gate.zero_extra_builds);
        let enabled = config.family_shares();
        let train = config.effective_train().is_some() && stage == RunStage::TipBefore;
        // Scoped adapters expose their complete inventory for author requests.
        // A candidate's sampled listing cannot stand for that inventory.
        let name = if train {
            "author"
        } else if enabled {
            match stage {
                RunStage::Agent => "author",
                RunStage::Gate => "gate",
                RunStage::TipBefore => "candidate",
                RunStage::TipAfter | RunStage::Other => "nightly",
            }
        } else {
            "legacy"
        };
        self.families.retain(|_, d| {
            let f = &mut d.family;
            if !enabled && (f.family_shares_only || f.schedule_cloud)
                || (enabled || train) && f.stage == Stage::Author && stage != RunStage::Agent
            {
                return false;
            }
            let scoped = f.list.as_deref().is_some_and(|s| s.contains("{stage}"));
            f.stage_history = enabled
                && !train
                && scoped
                && matches!(stage, RunStage::Gate | RunStage::TipBefore);
            if train {
                // A train keeps `defer_platforms` as declared, as a candidate does: a family
                // that defers Linux runs on macOS alone, even though Linux has a canonical
                // host. Dropping the deferral made every train wait for that host's evidence,
                // and for nothing at all while it was offline.
                f.harness_advisories = false;
            }
            if enabled || train {
                if matches!(f.stage, Stage::Nightly | Stage::AfterMaster)
                    && f.kind == Kind::Regression
                    && f.native_tier != NativeTier::Scheduled
                {
                    f.native_tier = NativeTier::Scheduled;
                    f.schedule_hours = std::num::NonZeroU16::new(24).unwrap();
                }
                f.stage = f.stage.legacy();
            } else {
                if scoped {
                    f.gate_list_paths.clear();
                }
                f.harness_advisories = false;
                f.cpu_minutes = None;
                f.stage = f.legacy_stage.unwrap_or(match f.stage {
                    Stage::Gate | Stage::Tip | Stage::AfterMaster => f.stage,
                    _ => Stage::Gate,
                });
            }
            // Replay a scheduled check with the sweep's inventory and result key.
            // The run itself still belongs to the author.
            let adapter_stage = if stage == RunStage::Agent && enabled && f.scheduled(config) {
                "nightly"
            } else {
                name
            };
            for cmd in [&mut f.list, &mut f.run].into_iter().flatten() {
                if cmd.contains("{stage}") {
                    *cmd = cmd.replace("{stage}", adapter_stage);
                }
            }
            true
        });
        self.covered_by
            .retain(|from, to| self.families.contains_key(from) && self.families.contains_key(to));
    }
}
