//! The regression checks that tip verification needs a pass for, keyed at one commit (see "Tip
//! verification" in `docs/ignite.md`).

#[path = "native.rs"]
mod native;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, InputHash, TreeId};
use ignite_core::manifest::{Adapter, Family, Kind};
use ignite_core::protocol::Class;
use ignite_core::protocol::hub::{CheckState, IncompleteReason, ListingKey, ResultKey};
use ignite_core::traits::{Reserve, Result};

use super::listings::{Kept, Listing, Origin};
use super::prepare::on_threads;
use super::{CheckRun, Checks, LISTING_BUILD_FAILED, OpenTree, Prepared, RunOptions, UNRESOLVED};
use crate::server::Context;
use crate::tip::{
    CachedTipSet, FamilyFilter, ListingPhase, TipCheck, TipCheckKind, TipSet, Unlisted,
};

impl Checks {
    /// The regression checks for this phase, keyed in `tree`. Checks switched off as flaky are
    /// left out of the required set.
    ///
    /// A family that needs a build to list on another platform uses the listing that platform
    /// publishes, as does any nextest family that requires a pass there. Its check names and
    /// observed inputs can differ from this machine's. The round can run its own checks while
    /// it waits for the other platform's listing and results.
    ///
    /// A family that cannot be listed, one whose products cannot be built for its listing, and
    /// a check whose inputs cannot be resolved are not errors: they come back in
    /// [`TipSet::unlisted`], so the other families still verify and the tip waits for these.
    ///
    /// The listing's builds and commands ask for cores in `class`. In the `tip` class they may
    /// draw on the tip reserve, because a round lists its checks before it knows which must
    /// pass for `master` to move.
    pub(crate) fn regression_checks_for(
        &self,
        ctx: &Context,
        tree: &TreeId,
        phase: ListingPhase,
        class: Class,
    ) -> Result<TipSet> {
        let (checks, tree) = self.open(ctx, tree)?;
        Ok(checks.regression_in(
            ctx,
            &tree,
            phase,
            false,
            class,
            &std::collections::BTreeSet::new(),
            FamilyFilter::All,
        ))
    }

    /// A gate may have displaced specific recent catches before the family
    /// became scheduled. Keep only those names in the candidate's obligation.
    #[cfg(test)]
    pub(crate) fn regression_with_witnesses(
        &self,
        ctx: &Context,
        tree: &TreeId,
        phase: ListingPhase,
        witnesses: &std::collections::BTreeSet<CheckName>,
        off_platforms: &std::collections::BTreeSet<Os>,
    ) -> Result<TipSet> {
        self.regression_with_witnesses_in(
            ctx,
            tree,
            phase,
            witnesses,
            off_platforms,
            FamilyFilter::All,
        )
    }

    /// Partition the candidate's own families before preparing any listing products.
    pub(crate) fn regression_with_witnesses_in(
        &self,
        ctx: &Context,
        tree: &TreeId,
        phase: ListingPhase,
        witnesses: &std::collections::BTreeSet<CheckName>,
        off_platforms: &std::collections::BTreeSet<Os>,
        filter: FamilyFilter<'_>,
    ) -> Result<TipSet> {
        let (mut checks, mut tree) = self.open(ctx, tree)?;
        if let FamilyFilter::Optional { deadline, .. } = filter {
            tree.list_until = Some(deadline);
            if tree.listing_expired(ctx) {
                return Ok(TipSet::default());
            }
        }
        tree.signals.required.extend(witnesses.iter().cloned());
        if ctx.config.effective_train().is_some() {
            for regression in ctx.hub.open_regressions()? {
                if regression.retiring {
                    tree.signals.required.remove(&regression.check);
                } else if !regression.off {
                    tree.signals.required.insert(regression.check);
                }
            }
            if let Some(narrowed) = filter.narrowed() {
                checks.select_edited(ctx, &mut tree, narrowed, |name, family| {
                    phase.includes(family.builds) && filter.includes(name, family.builds)
                });
            }
            return Ok(checks.regression_in(
                ctx,
                &tree,
                phase,
                false,
                Class::Tip,
                &BTreeSet::new(),
                filter,
            ));
        }
        if ctx.config.family_shares() {
            // A scoped adapter must know about pending deletions before it
            // lists. Missing history cannot be evidence that a name is gone.
            tree.signals
                .required
                .extend(ctx.hub.open_regressions()?.into_iter().map(|r| r.check));
        }
        let mut scheduled = std::collections::BTreeSet::new();
        for check in witnesses {
            if let Some(declaration) = checks.settings.manifest.families.get_mut(check.family())
                && declaration.family.scheduled(&ctx.config)
            {
                scheduled.insert(check.family());
                declaration.family.native_tier = ignite_core::manifest::NativeTier::Candidate;
            }
        }
        let mut set =
            checks.regression_in(ctx, &tree, phase, false, Class::Tip, off_platforms, filter);
        let required = |check: &TipCheck| {
            !scheduled.contains(check.family.as_str()) || witnesses.contains(&check.check)
        };
        set.checks.retain(required);
        set.off.retain(required);
        Ok(set)
    }

    /// The families whose `stage` leaves them to the sweep after `master` moves, by name,
    /// including those another machine runs.
    pub(crate) fn after_master_families(&self) -> std::collections::BTreeSet<String> {
        self.settings
            .manifest
            .families
            .iter()
            .filter(|(_, declared)| declared.family.after_master())
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// The families the manifest declares of kind exploration, by name.
    pub(crate) fn exploration_families(&self) -> std::collections::BTreeSet<String> {
        self.settings
            .manifest
            .families
            .iter()
            .filter(|(_, declared)| declared.family.kind == Kind::Exploration)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Keys an ancestor's regression checks without building products or running lists.
    pub(crate) fn cached_regression_checks(
        &self,
        ctx: &Context,
        tree: &TreeId,
    ) -> Result<CachedTipSet> {
        let (checks, tree) = self.open(ctx, tree)?;
        Ok(CachedTipSet {
            listing: checks.regression_in(
                ctx,
                &tree,
                ListingPhase::All,
                true,
                Class::Tip,
                &std::collections::BTreeSet::new(),
                FamilyFilter::All,
            ),
            covered_by: checks.covered_by().clone(),
        })
    }

    #[cfg(test)]
    pub(crate) fn regression_checks(&self, ctx: &Context, tree: &TreeId) -> Result<TipSet> {
        self.regression_checks_for(ctx, tree, ListingPhase::All, Class::Tip)
    }

    /// Lists a phase using the candidate's manifests, including families this machine cannot run.
    ///
    /// A family left out of this machine's `tip_families` is never listed here, so nothing is
    /// built for it. Outside the build phase its checks are keyed from the listing another
    /// machine kept at the hub, as for another platform's listing, and none of them is runnable
    /// here. A slow machine that listed every family built products for families whose checks
    /// faster machines had already claimed.
    #[allow(clippy::too_many_arguments)]
    fn regression_in(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        phase: ListingPhase,
        cached_only: bool,
        class: Class,
        off_platforms: &std::collections::BTreeSet<Os>,
        filter: FamilyFilter<'_>,
    ) -> TipSet {
        let train = (class == Class::Tip && ctx.config.effective_train().is_some()).then_some((
            ctx,
            &tree.signals.required,
            tree.gate_paths.groups(),
        ));
        let among: Vec<(&str, &Family)> = self
            .settings
            .manifest
            .families
            .iter()
            .filter(|(name, declared)| {
                let family = &declared.family;
                family.kind == Kind::Regression
                    && phase.includes(family.builds)
                    && filter.includes(name, family.builds)
                    && !tree.gate_paths.lists_nothing(name)
                    && if train.is_some() {
                        family.train_required()
                            || witnesses_for(&tree.signals.required, name).next().is_some()
                    } else {
                        !(class == Class::Tip && family.scheduled(&ctx.config))
                    }
            })
            .map(|(name, declared)| (name.as_str(), &declared.family))
            .collect();
        if among.is_empty() {
            return TipSet {
                partial: tree.gate_paths.partial(),
                declared_families: self.settings.declared.clone(),
                ..TipSet::default()
            };
        }
        let shared = ctx.config.effective_candidate().is_some() && class == Class::Tip;
        let assigned = |name: &str, family: &Family| {
            if !shared {
                return self.verifies_in_tip_rounds(name);
            }
            if family.platforms.is_any() {
                return ctx.config.portable_verifier_without(name, off_platforms)
                    == Some(self.settings.os);
            }
            self.families().any(|(own, _)| own == name)
        };
        let local: Vec<_> = among
            .iter()
            .copied()
            .filter(|(name, family)| {
                listing_platforms(family, train.is_some())
                    .is_none_or(|os| os.contains(&self.settings.os))
                    && (train.is_none() || !family.defer_platforms.contains(&self.settings.os))
                    && (!family.machine_relative || self.families().any(|(own, _)| own == *name))
                    && assigned(name, family)
            })
            .collect();
        let mut set = TipSet {
            partial: tree.gate_paths.partial(),
            defer_platforms: among
                .iter()
                .filter(|(_, family)| !family.defer_platforms.is_empty())
                .map(|(name, family)| ((*name).to_owned(), family.defer_platforms.clone()))
                .collect(),
            declared_families: self.settings.declared.clone(),
            ..TipSet::default()
        };
        if phase != ListingPhase::PeerBuild && !local.is_empty() {
            // A round lists its checks before it knows which must pass for `master` to move,
            // so listing, and the builds it needs, may draw on the tip reserve.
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
            let prepared = if cached_only {
                let kept = self.kept_listings(ctx, tree, &local);
                self.key_kept_checks(ctx, tree, &local, kept)
            } else {
                let groups = tree.gate_paths.groups();
                self.prepare_families(ctx, tree, &local, &options, &mut run, None, groups, None)
            };
            if train.is_some() {
                log_listing(phase, &run);
            }
            if tree.listing_expired(ctx) {
                return TipSet::default();
            }
            self.add_regression_checks(&local, prepared, Some(&run), &mut set, train);
        }
        if phase != ListingPhase::Build && !tree.listing_expired(ctx) {
            self.add_foreign_listings(ctx, tree, &among, &local, class, &mut set);
        }
        set
    }

    fn add_foreign_listings(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &[(&str, &Family)],
        local: &[(&str, &Family)],
        class: Class,
        set: &mut TipSet,
    ) {
        let train = (class == Class::Tip && ctx.config.effective_train().is_some()).then_some((
            ctx,
            &tree.signals.required,
            tree.gate_paths.groups(),
        ));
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
                reader.add_regression_checks(&remote, prepared, None, set, train);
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

    /// Whether this machine's `tip_families`, when it has the list, names `family`.
    fn verifies_in_tip_rounds(&self, family: &str) -> bool {
        self.settings
            .tip_families
            .as_ref()
            .is_none_or(|list| list.iter().any(|f| f == family))
    }

    /// Restores listings that other platforms need if the hub missed them or evicted them.
    pub(super) fn share_platform_listings(
        &self,
        prepared: &[Prepared],
        shared: bool,
        hashes: &HashMap<String, InputHash>,
    ) {
        let keys: Vec<_> = self
            .families()
            .filter(|(name, family)| {
                (shared || listing_platforms(family, false).is_some())
                    && prepared.iter().any(|part| part.family == *name)
            })
            .filter_map(|(family, _)| {
                Some(ListingKey {
                    family: family.to_owned(),
                    hash: hashes.get(family)?.clone(),
                })
            })
            .collect();
        self.cache.share_listings(&keys);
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
        let kept = keys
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

    /// A kept listing is usable only while its sources still match the candidate's tree.
    fn key_kept_checks(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &[(&str, &Family)],
        mut kept: HashMap<String, (ListingKey, Arc<Kept>)>,
    ) -> Vec<Prepared> {
        let work = among
            .iter()
            .filter_map(|&(name, family)| {
                let (key, kept) = kept.remove(name)?;
                Some((name, family, key, kept))
            })
            .collect();
        on_threads(work, |(name, family, key, kept), _| {
            let kept = Arc::unwrap_or_clone(kept);
            let listing = Listing {
                partial: false,
                checks: kept.checks,
                origin: Origin::Kept {
                    key,
                    sources: kept.sources.clone(),
                },
                reads: kept.reads,
            };
            // A foreign or cached listing bypasses prepare_family. Check it
            // against the same ledger before any result can be reused.
            if ctx.config.family_shares()
                && super::prepare::retirement::check(self, name, &listing.checks).is_err()
            {
                return None;
            }
            let (keyed, broken, sources) =
                self.key_listing(ctx, tree, (name, family), &listing, None);
            (sources.as_ref() == Some(&kept.sources)).then_some(Prepared {
                family: name.to_owned(),
                keyed,
                broken,
            })
        })
        .into_iter()
        .filter_map(|(prepared, _)| prepared)
        .collect()
    }

    /// Reads the hub's check states for `family` without per-area counts: families with thousands
    /// of checks otherwise exceed the 30 s HTTP timeout. Returns the hub error rather than falling
    /// back to an empty map, which would treat switched-off checks as on and run or bisect them.
    pub(crate) fn check_states(&self, family: &str) -> Result<HashMap<CheckName, CheckState>> {
        let no_areas = [String::new()];
        self.history.stats_in(family, &no_areas).map(|stats| {
            stats
                .checks
                .into_iter()
                .map(|entry| (entry.check, entry.state))
                .collect()
        })
    }

    /// Adds one platform's prepared checks, or the missing listing, to the round.
    fn add_regression_checks(
        &self,
        among: &[(&str, &Family)],
        prepared: Vec<Prepared>,
        run: Option<&CheckRun>,
        set: &mut TipSet,
        train: Option<TrainSignals<'_>>,
    ) {
        let mut prepared: HashMap<_, _> = prepared
            .into_iter()
            .map(|part| (part.family.clone(), part))
            .collect();
        for &(name, family) in among {
            let runs_here = run.is_some() && self.families().any(|(own, _)| own == name);
            let platforms = match family.platforms.tip_platforms() {
                Some(_) if listing_platforms(family, train.is_some()).is_some() => {
                    vec![self.settings.os]
                }
                Some(list) => list.to_vec(),
                None => Vec::new(),
            };
            let Some(mut prepared) = prepared.remove(name) else {
                set.unlisted.push(unlisted_listing(
                    name,
                    missing_listing(name, self.settings.os, run),
                    runs_here,
                    platforms,
                ));
                continue;
            };
            for broken in &prepared.broken {
                if let Some((_, witnesses, _)) = train
                    && !family.train_required()
                    && !witnesses.contains(&broken.check)
                    && !broken.check.as_str().ends_with(":listing")
                {
                    continue;
                }
                set.unlisted.push(Unlisted {
                    name: broken.check.clone(),
                    family: prepared.family.clone(),
                    // Only an invalid manifest entry uses the words the report groups by.
                    message: format!(
                        "the inputs of {}{}{}",
                        broken.check,
                        if broken.reason == Some(IncompleteReason::InvalidEntry) {
                            UNRESOLVED
                        } else {
                            " could not be read: "
                        },
                        broken.message.as_deref().unwrap_or_default()
                    ),
                    reportable: runs_here,
                    platforms: platforms.clone(),
                });
            }
            let mut states = match self.check_states(name) {
                Ok(states) => states,
                Err(error) => {
                    let message =
                        format!("could not read which checks of {name} are switched off: {error}");
                    set.unlisted
                        .push(unlisted_listing(name, message, false, platforms));
                    continue;
                }
            };
            // A listing of the edited files says nothing of the family's other checks.
            let partial = set.partial.contains(name);
            if prepared.broken.is_empty() && !partial {
                set.authoritative_listings
                    .entry(prepared.family.clone())
                    .or_default()
                    .extend(prepared.keyed.iter().map(|k| k.listed.check.clone()));
            }
            if let Some((ctx, witnesses, _)) = train
                && !family.builds
            {
                for (check, state) in &mut states {
                    if *state == CheckState::Off
                        && (family.always
                            || ctx.config.rules.is_protected(check.as_str())
                            || witnesses.contains(check))
                    {
                        *state = CheckState::Uncached;
                    }
                }
            }
            if let Some((_, witnesses, groups)) = train {
                // A train's partial listing holds the whole group of each witness.
                let grouped = partial && groups.contains_key(name);
                if platforms.is_empty() && (!partial || grouped) {
                    let complete = if grouped {
                        prepared.broken.is_empty()
                    } else {
                        run.is_some_and(|run| run.authoritative_listings.contains_key(name))
                    };
                    require_train_witnesses(name, &prepared, witnesses, complete, set);
                }
                if !family.train_required() {
                    prepared
                        .keyed
                        .retain(|keyed| witnesses.contains(&keyed.listed.check));
                }
            }
            add_keyed_checks(self, family, &prepared, &states, runs_here, platforms, set);
        }
    }
}

/// What a train's listing must name: the context, the witnesses, and the groups listed for them
/// in the families listed only in part.
type TrainSignals<'a> = (
    &'a Context,
    &'a BTreeSet<CheckName>,
    &'a BTreeMap<String, Vec<String>>,
);

fn witnesses_for<'a>(
    witnesses: &'a BTreeSet<CheckName>,
    family: &str,
) -> impl Iterator<Item = &'a CheckName> {
    witnesses.iter().filter(move |name| name.family() == family)
}

/// Requires each train witness of `family` that its listing names. The hub keeps the witnesses
/// of every receipt in the train, so a later commit in the same train can rename or delete one.
/// When `complete`, the family was listed here in full with every entry keyed, so a witness it
/// leaves out no longer exists and is dropped: waiting for it once stalled a train for hours
/// with nothing logged or reported. Otherwise the listing proves nothing and the round waits.
fn require_train_witnesses(
    family: &str,
    prepared: &Prepared,
    witnesses: &BTreeSet<CheckName>,
    complete: bool,
    set: &mut TipSet,
) {
    for check in witnesses_for(witnesses, family) {
        if prepared
            .keyed
            .iter()
            .any(|keyed| &keyed.listed.check == check)
            || prepared.broken.iter().any(|broken| &broken.check == check)
        {
            continue;
        }
        if complete {
            set.dropped_witnesses.push(check.clone());
            continue;
        }
        set.unlisted.push(Unlisted {
            name: check.clone(),
            family: family.to_owned(),
            message: format!("the train listing did not include required witness {check}"),
            reportable: false,
            platforms: Vec::new(),
        });
    }
}

fn add_keyed_checks(
    checks: &Checks,
    family: &Family,
    prepared: &Prepared,
    states: &HashMap<CheckName, CheckState>,
    runs_here: bool,
    platforms: Vec<Os>,
    set: &mut TipSet,
) {
    let keys_for: Vec<Option<Os>> = if family.platforms.is_any() {
        vec![None]
    } else {
        platforms.into_iter().map(Some).collect()
    };
    let mut paths = HashMap::new();
    for keyed in &prepared.keyed {
        let state = states
            .get(&keyed.listed.check)
            .copied()
            .unwrap_or(CheckState::On);
        // A check switched off is not needed, but the one this machine would run is
        // kept apart: tip verification cuts its batches over it too.
        let off = state == CheckState::Off;
        let inputs: &Arc<[String]> = paths
            .entry(Arc::as_ptr(&keyed.inputs))
            .or_insert_with(|| keyed.inputs.iter().map(|(p, _)| p.clone()).collect());
        for &platform in &keys_for {
            let runnable = runs_here && platform.is_none_or(|os| os == checks.settings.os);
            let key = if platform == keyed.key.platform {
                keyed.key.clone()
            } else {
                ResultKey {
                    check: keyed.listed.check.clone(),
                    hash: checks.hash_for(
                        family,
                        &keyed.inputs,
                        keyed.listed.digest.as_deref(),
                        platform,
                    ),
                    platform,
                }
            };
            let check = TipCheck {
                check: keyed.listed.check.clone(),
                family: prepared.family.clone(),
                key,
                inputs: Arc::clone(inputs),
                runnable,
                reuse: state == CheckState::On,
                machine_relative: family.machine_relative,
                kind: if family.builds {
                    TipCheckKind::Build
                } else if family.stage_history && keyed.listed.candidate_required {
                    TipCheckKind::Witness
                } else {
                    TipCheckKind::Other
                },
            };
            match (off, runnable) {
                (false, _) => set.checks.push(check),
                (true, _) if runnable || family.builds => set.off.push(check),
                (true, _) => {}
            }
        }
    }
}

/// An unlisted placeholder for `family` when its listing or check states are unavailable.
fn unlisted_listing(
    family: &str,
    message: String,
    reportable: bool,
    platforms: Vec<Os>,
) -> Unlisted {
    Unlisted {
        name: CheckName::new(format!("{family}:listing"))
            .unwrap_or_else(|_| unreachable!("a family name and a word make a check name")),
        family: family.to_owned(),
        message,
        reportable,
        platforms,
    }
}

/// The platforms that must supply their own listing. Outside trains, a buildless JSONL
/// family can share a listing if it does not use a machine's calibration.
fn listing_platforms(family: &Family, train: bool) -> Option<&[Os]> {
    let platforms = family.platforms.tip_platforms()?;
    let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
    (train || family.machine_relative || family.adapter == Adapter::Nextest || !needs.is_empty())
        .then_some(platforms)
}

/// A local listing has a command or build failure to report. For a foreign listing, the
/// platform that owns it reports any failure it encountered.
fn missing_listing(name: &str, os: Os, run: Option<&CheckRun>) -> String {
    let Some(run) = run else {
        return format!("waiting for the {os} listing of {name}");
    };
    if let Some((_, output)) = run
        .incomplete_families
        .iter()
        .find(|(family, _)| family == name)
    {
        return format!(
            "the family {name} could not be listed; see {}",
            output.display()
        );
    }
    if let Some((_, product)) = run
        .listing_build_failures
        .iter()
        .find(|(family, _)| family == name)
    {
        return format!("a product the listing of {name}{LISTING_BUILD_FAILED}{product}");
    }
    format!("the family {name} could not be listed")
}

/// Writes how long a train round's listing took, by family and by step, to the round's log.
/// A round that ran no check for 45 minutes logged only that it was listing. The seconds are
/// added over families listed at once, and the parts of a listing also overlap, so the line says
/// so: train 33's two parts were read as 471 and then 1,479 seconds of waiting.
fn log_listing(phase: ListingPhase, run: &CheckRun) {
    let lines = [
        super::time_lines::listed_line(run),
        super::time_lines::slow_line(run),
    ];
    for (label, text) in lines.into_iter().flatten() {
        eprintln!("ignite: {phase:?} families, seconds added over families: {label}: {text}");
    }
}
