//! An automatic switch on a previously fixed build can outlive its ticket.
//! A cached pass from before the switch cannot qualify the next tip.

use super::{TipRun, TipSet};
use crate::server::Context;
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::{Outcome, hub::ResultKey};
use ignite_core::tipround::shared::{BuildRepair, Command};
use ignite_core::traits::{Error, Result};
use std::collections::{BTreeMap, HashMap};

impl TipSet {
    pub(super) fn require_repairs(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        verifier: &super::TipVerifier,
    ) -> Result<BTreeMap<CheckName, BuildRepair>> {
        let checks: Vec<_> = self
            .off
            .iter()
            .filter(|c| c.is_build())
            .map(|c| c.check.clone())
            .collect();
        if checks.is_empty() || ctx.config.effective_candidate().is_none() {
            return Ok(BTreeMap::new());
        }
        let repairs = verifier
            .verifier_command(ctx, Command::OffBuilds { checks })?
            .builds;
        for repair in repairs.values() {
            if !ctx.git.is_ancestor(&repair.landed, tip)? {
                return Err(Error::Conflict(format!(
                    "tip {tip} does not include the repair at {}",
                    repair.landed
                )));
            }
        }
        self.off.retain(|check| {
            if !repairs.contains_key(&check.check) {
                if check.is_build() {
                    self.unlisted.push(super::Unlisted {
                        name: check.check.clone(),
                        family: check.family.clone(),
                        message: format!("The required build {} is switched off and has no automatic repair to verify.", check.check),
                        reportable: false,
                        platforms: check.key.platform.into_iter().collect(),
                    });
                }
                return true;
            }
            let mut required = check.clone();
            required.reuse = false;
            self.checks.push(required);
            false
        });
        Ok(repairs)
    }
}

impl super::TipVerifier {
    pub(super) fn restore_builds(
        &self,
        ctx: &Context,
        tip: &Commit,
        checks: &[super::TipCheck],
        repairs: &BTreeMap<CheckName, BuildRepair>,
        runs: &HashMap<ResultKey, TipRun>,
    ) -> Result<()> {
        for check in checks.iter().filter(|c| c.runnable) {
            if let Some(repair) = repairs.get(&check.check)
                && runs.get(&check.key).is_some_and(|run| {
                    run.outcome == Outcome::Pass && run.input_hash.as_ref() == Some(&check.key.hash)
                })
            {
                let platform = self.canonical_platform(ctx).ok_or_else(|| {
                    Error::Conflict("cannot restore a build without a canonical host".into())
                })?;
                super::candidate::require_current_policy(ctx)?;
                self.request(
                    ctx,
                    Command::BuildPassed {
                        platform,
                        key: check.key.clone(),
                        repair: repair.clone(),
                        commit: tip.clone(),
                    },
                )?;
            }
        }
        Ok(())
    }
}

impl TipSet {
    /// Adds the listing of another phase to this one.
    pub(super) fn append(&mut self, other: Self) {
        self.defer_platforms.extend(other.defer_platforms);
        self.checks.extend(other.checks);
        self.unlisted.extend(other.unlisted);
        self.repeated_listings.extend(other.repeated_listings);
        self.off.extend(other.off);
        self.partial.extend(other.partial);
        self.dropped_witnesses.extend(other.dropped_witnesses);
        self.declared_families.extend(other.declared_families);
        for (family, listed) in other.authoritative_listings {
            self.authoritative_listings
                .entry(family)
                .or_default()
                .extend(listed);
        }
    }
}
