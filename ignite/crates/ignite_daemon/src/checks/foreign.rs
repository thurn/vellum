//! Foreign-platform kept listings for tip verification, with a local fallback when a
//! `[train] helpers` machine sweeps `master` and the hub has already evicted the canonical
//! verifier's kept listing of a portable family.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ignite_core::config::Os;
use ignite_core::manifest::Family;
use ignite_core::protocol::Class;
use ignite_core::protocol::hub::ListingKey;
use ignite_core::traits::Reserve;

use super::super::listings::Kept;
use super::super::{CheckRun, Checks, OpenTree, Prepared, RunOptions};
use super::listing_platforms;
use crate::server::Context;
use crate::tip::{FamilyFilter, TipSet};

impl Checks {
    pub(super) fn helper_sweep(
        &self,
        ctx: &Context,
        train: bool,
        filter: FamilyFilter<'_>,
    ) -> bool {
        train
            && matches!(filter, FamilyFilter::Edited(narrowed) if !narrowed.required)
            && ctx.config.train_helper(&self.settings.hostname)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn add_foreign_listings(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &[(&str, &Family)],
        local: &[(&str, &Family)],
        class: Class,
        helper_fallback: bool,
        set: &mut TipSet,
    ) {
        let train = (class == Class::Tip && ctx.config.effective_train().is_some()).then_some((
            ctx,
            &tree.signals.required,
            tree.gate_paths.groups(),
        ));
        let mut local_fallback: Vec<(&str, &Family)> = Vec::new();
        for os in [Os::Macos, Os::Windows].into_iter().chain(
            (ctx.config.effective_candidate().is_some() && class == Class::Tip)
                .then_some(Os::Linux),
        ) {
            if tree.listing_expired(ctx) {
                return;
            }
            let remote: Vec<_> = among
                .iter()
                .copied()
                .filter(|(name, family)| {
                    // On this machine's own platform, a family not listed here is one it does not
                    // run (machine-relative) or does not verify in tip rounds.
                    let listed_here = if train.is_some() && family.platforms.is_any() {
                        // A portable result need not carry an OS, but its authoritative
                        // listing (for example from nextest) can be platform-specific.
                        ctx.config.portable_verifier(name) == Some(os)
                    } else {
                        listing_platforms(family, train.is_some())
                            .is_some_and(|list| list.contains(&os))
                    };
                    listed_here
                        && (train.is_none() || !family.defer_platforms.contains(&os))
                        && (os != self.settings.os || !local.iter().any(|(own, _)| own == name))
                })
                .collect();
            if !remote.is_empty() {
                let mut settings = self.settings.clone();
                settings.os = os;
                let reader = self.with_settings(settings);
                let prepared = reader.foreign_checks(ctx, tree, &remote);
                if helper_fallback {
                    let found: HashSet<&str> =
                        prepared.iter().map(|part| part.family.as_str()).collect();
                    let (fallback, keep): (Vec<_>, Vec<_>) =
                        remote.into_iter().partition(|(name, family)| {
                            !found.contains(*name)
                                && family.platforms.is_any()
                                && self.families().any(|(own, _)| own == *name)
                                && listing_platforms(family, true)
                                    .is_none_or(|list| list.contains(&self.settings.os))
                                && !family.defer_platforms.contains(&self.settings.os)
                                && !family.machine_relative
                        });
                    reader.add_regression_checks(&keep, prepared, None, set, train);
                    local_fallback.extend(fallback);
                } else {
                    reader.add_regression_checks(&remote, prepared, None, set, train);
                }
            }
        }
        // When the hub evicted the canonical verifier's kept listing of a portable family, a
        // helper sweeping `master` lists the family locally instead of dropping its checks.
        if !local_fallback.is_empty() && !tree.listing_expired(ctx) {
            let options = RunOptions {
                verb: "tip".to_owned(),
                class,
                stage: crate::checks::stage_of(class),
                rerun: false,
                ticket: None,
                session: None,
                reserve: (class == Class::Tip).then_some(Reserve::TipRound),
            };
            let mut run = CheckRun::default();
            let groups = tree.gate_paths.groups();
            let prepared = self.prepare_families(
                ctx,
                tree,
                &local_fallback,
                &options,
                &mut run,
                None,
                groups,
                None,
            );
            if !tree.listing_expired(ctx) {
                self.add_regression_checks(&local_fallback, prepared, Some(&run), set, train);
            }
        }
        let kept_only: Vec<_> = among
            .iter()
            .copied()
            .filter(|(name, family)| {
                listing_platforms(family, train.is_some()).is_none()
                    && !local.iter().any(|(own, _)| own == name)
                    && (train.is_none() || ctx.config.portable_verifier(name).is_none())
            })
            .collect();
        if !kept_only.is_empty() {
            let prepared = if train.is_some() {
                Vec::new()
            } else {
                self.foreign_checks(ctx, tree, &kept_only)
            };
            self.add_regression_checks(&kept_only, prepared, None, set, train);
        }
    }

    /// Keys the other platform's kept listings just as its runner does, including its observed
    /// reads. A missing or stale listing leaves the family waiting for that platform to list.
    fn foreign_checks(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &[(&str, &Family)],
    ) -> Vec<Prepared> {
        let hashes = self.listing_hashes(ctx, tree, among);
        let keys: Vec<_> = hashes
            .into_iter()
            .map(|(family, hash)| ListingKey { family, hash })
            .collect();
        let Ok(answers) = ctx.hub.listings(&keys) else {
            return Vec::new();
        };
        let kept: HashMap<_, _> = keys
            .into_iter()
            .zip(answers)
            .filter_map(|(key, answer)| {
                let mut kept: Kept = serde_json::from_str(&answer?).ok()?;
                kept.checks = self.share_entries(&key.family, kept.checks);
                (kept.reads.is_some() || !self.observes(&key.family))
                    .then(|| (key.family.clone(), (key, Arc::new(kept))))
            })
            .collect();
        self.key_kept_checks(ctx, tree, among, kept)
    }
}
