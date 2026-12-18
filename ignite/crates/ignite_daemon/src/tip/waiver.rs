//! A waiver can defer an absent peer result until the assigned host returns.
//! It cannot erase a failure, prove a build, or discharge a regression witness.
use std::collections::{BTreeSet, HashMap, HashSet};

use ignite_core::config::Os;
use ignite_core::ids::CheckName;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::waiver::{Missing, PlatformWaiver};
use ignite_core::traits::{Error, Result};

use super::{TipCheck, TipRun, Unlisted, coverage::Deferrals};

#[derive(Default)]
pub(super) struct Waivers {
    pub grants: Vec<PlatformWaiver>,
    pub used: Vec<Missing>,
    pub confirmation: Option<i64>,
}

pub(super) fn local_deferred(local: Option<Os>, deferred: &Deferrals) -> BTreeSet<String> {
    local
        .and_then(|os| deferred.get(&os))
        .into_iter()
        .flatten()
        .map(|check| check.family().to_owned())
        .collect()
}

impl Waivers {
    pub fn accept(&mut self, confirmation: Option<i64>) -> Result<()> {
        if confirmation.is_some() == self.used.is_empty() {
            return Err(Error::Conflict(
                "the hub did not confirm the missing native evidence".into(),
            ));
        }
        self.confirmation = confirmation;
        Ok(())
    }

    pub fn defer(
        &mut self,
        now: Timestamp,
        exact: &HashSet<CheckName>,
        checks: &mut Vec<TipCheck>,
        unlisted: &mut Vec<Unlisted>,
        verdicts: &HashMap<ResultKey, TipRun>,
        deferred: &mut Deferrals,
    ) {
        let mut covered = |os: Os, name: &CheckName, key: Option<ResultKey>| {
            let family = name.family();
            let Some(grant) = self.grants.iter().find(|g| {
                !g.scheduled && g.platform == os && g.scope == family && now < g.expires_at
            }) else {
                return false;
            };
            self.used.push(Missing {
                grant: grant.id,
                platform: os,
                family: family.to_owned(),
                key,
            });
            deferred.entry(os).or_default().push(name.clone());
            true
        };
        checks.retain(|check| {
            check.runnable
                || exact.contains(&check.check)
                || verdicts.contains_key(&check.key)
                || check
                    .key
                    .platform
                    .is_none_or(|os| !covered(os, &check.check, Some(check.key.clone())))
        });
        unlisted.retain_mut(|missing| {
            if missing.reportable
                || missing.platforms.is_empty()
                || exact.iter().any(|check| check.family() == missing.family)
            {
                return true;
            }
            missing
                .platforms
                .retain(|&os| !covered(os, &missing.name, None));
            !missing.platforms.is_empty()
        });
    }
}
