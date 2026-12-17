//! Moves master and records the verification that let it advance.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use ignite_core::config::Config;
use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::hub::{ResultKey, TipState, TipVerified};
use ignite_core::protocol::promotion::{PromotedCommit, VerifiedPrefix};
use ignite_core::traits::{Push, Result};

use super::{Listed, TipCheck, TipOutcome, TipSet, TipVerifier, Unlisted};
use crate::server::Context;

/// What a tip's listings say about the checks the hub asked about: open regressions, and
/// checks a landing retired as deleted that no verified tip has confirmed yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Listings {
    /// Checks a successful authoritative listing of their family left out.
    pub absent: Vec<CheckName>,
    /// Checks a successful authoritative listing of their family still names.
    pub listed: Vec<CheckName>,
}

/// `listings` with an empty listing added for each family of `checks` that the candidate's
/// manifests no longer declare. Such a family has no `list` command left to run and none of its
/// checks can run, so each of them is as deleted as one its family's listing leaves out. An empty
/// `declared` means the candidate's manifests were not read, which says nothing either way.
pub(super) fn with_undeclared<'a>(
    mut listings: BTreeMap<String, BTreeSet<CheckName>>,
    declared: &BTreeSet<String>,
    checks: impl IntoIterator<Item = &'a CheckName>,
) -> BTreeMap<String, BTreeSet<CheckName>> {
    if declared.is_empty() {
        return listings;
    }
    for check in checks {
        if !declared.contains(check.family()) {
            listings.entry(check.family().to_owned()).or_default();
        }
    }
    listings
}

/// Sorts `regressions` by what this tip's successful authoritative listings say of them,
/// leaving out any family that had an unlisted entry or explicit deferral, whose listing says
/// nothing either way.
pub(super) fn regression_listings(
    regressions: &HashSet<CheckName>,
    unlisted: &[Unlisted],
    explicit_deferred: &BTreeSet<String>,
    authoritative_listings: &BTreeMap<String, BTreeSet<CheckName>>,
) -> Listings {
    let unlisted_families: HashSet<&str> =
        unlisted.iter().map(|entry| entry.family.as_str()).collect();
    let mut found = Listings::default();
    for check in regressions {
        let family = check.family();
        if explicit_deferred.contains(family) || unlisted_families.contains(family) {
            continue;
        }
        match authoritative_listings.get(family) {
            Some(listed) if listed.contains(check) => found.listed.push(check.clone()),
            Some(_) => found.absent.push(check.clone()),
            None => {}
        }
    }
    found.absent.sort();
    found.listed.sort();
    found
}

/// Displaced gate witnesses that are not in `checks` and have not been accounted for by
/// being switched off or confirmed absent from an authoritative listing of their family.
pub(super) fn missing_witnesses(
    witnesses: &BTreeSet<CheckName>,
    checks: &[TipCheck],
    off: &HashSet<CheckName>,
    unlisted: &[Unlisted],
    explicit_deferred: &BTreeSet<String>,
    authoritative_listings: &BTreeMap<String, BTreeSet<CheckName>>,
) -> Vec<CheckName> {
    let listed: HashSet<&CheckName> = checks.iter().map(|check| &check.check).collect();
    let unlisted_families: HashSet<&str> =
        unlisted.iter().map(|entry| entry.family.as_str()).collect();
    witnesses
        .iter()
        .filter(|witness| {
            if listed.contains(witness) || off.contains(*witness) {
                return false;
            }
            let family = witness.family();
            let confirmed_absent = !explicit_deferred.contains(family)
                && !unlisted_families.contains(family)
                && authoritative_listings
                    .get(family)
                    .is_some_and(|family_checks| !family_checks.contains(*witness));
            !confirmed_absent
        })
        .cloned()
        .collect()
}

impl TipVerifier {
    pub(super) fn record_listing(&mut self, listing: &TipSet) {
        self.listed.extend(
            listing
                .checks
                .iter()
                .chain(&listing.off)
                .filter(|check| check.runnable)
                .map(|check| Listed {
                    family: check.family.clone(),
                    check: check.check.clone(),
                    portable: check.key.platform.is_none(),
                }),
        );
    }

    /// Moves `master` to a tip whose every check passed and records it as verified.
    pub(super) fn move_master(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        regression_passes: Vec<ResultKey>,
        listings: Listings,
        failed_descendant: Option<&Commit>,
        checks: &[TipCheck],
    ) -> Result<TipOutcome> {
        require_legacy(ctx)?;
        let repository = &ctx.config.repository;
        // Continuous rounds must also serialize with train activation, even
        // when the local checkout has never seen the new switch.
        let lease = {
            let pin = failed_descendant.unwrap_or(tip);
            let holder = format!(
                "{}:promote:{}",
                ctx.machine,
                self.attempt.unwrap_or_default()
            );
            let payload = serde_json::json!({"commit":pin, "class":"tip", "machine":ctx.machine});
            let held = crate::land::lease::try_acquire(ctx, &holder, payload)?.map_err(|_| {
                ignite_core::traits::Error::Conflict(
                    "another writer holds the staging lease".into(),
                )
            })?;
            if ctx.config.effective_candidate().is_some() {
                let master = ctx.git.tip(&repository.master)?;
                let staging = ctx.git.tip(&repository.staging)?;
                if self.master_at_start.as_ref() != Some(&master)
                    || !ctx.git.is_ancestor(&master, tip)?
                    || !ctx.git.is_ancestor(tip, pin)?
                    || !ctx.git.is_ancestor(pin, &staging)?
                {
                    return Ok(TipOutcome::Superseded { by: master });
                }
                self.check_pin(ctx, pin)?;
                self.confirm_results(ctx, pin, checks, failed_descendant.is_none())?;
            }
            super::candidate::require_current_policy(ctx)?;
            if !held.confirmed() {
                return Err(ignite_core::traits::Error::Conflict(
                    "the promotion lease expired".into(),
                ));
            }
            held
        };
        let promoted = match ctx.git.push(&ctx.repo, tip, &repository.master)? {
            Push::Pushed { .. } => self
                .master_at_start
                .as_ref()
                .and_then(|base| self.promoted_commits(ctx, base, tip)),
            Push::Rejected { reason } => {
                // Another machine may have verified a later tip and moved `master` past this
                // one first. `master` then holds the tip already, so it is verified; reporting
                // it as stuck would hold up every landing that waits for its result.
                let moved_past = ctx
                    .git
                    .tip(&repository.master)
                    .and_then(|master| ctx.git.is_ancestor(tip, &master))
                    .unwrap_or(false);
                if !moved_past {
                    return Ok(self.master_stuck(ctx, tip, &reason));
                }
                None
            }
        };
        drop(lease);
        self.record_prefix(
            ctx,
            tip,
            regression_passes,
            listings,
            failed_descendant,
            promoted,
        )
    }

    /// While acquiring the lease, a peer may have reported a failure or restarted its
    /// attempt. A successful lookup from the beginning of the round is no longer sufficient.
    fn confirm_results(
        &mut self,
        ctx: &Context,
        pin: &Commit,
        checks: &[TipCheck],
        full: bool,
    ) -> Result<()> {
        use ignite_core::protocol::Outcome;
        let cached: Vec<_> = checks
            .iter()
            .filter(|c| c.reuse)
            .map(|c| c.key.clone())
            .collect();
        let hits = ctx.hub.lookup(&cached)?;
        if hits.len() != cached.len()
            || hits.iter().zip(&cached).any(|(hit, key)| {
                hit.as_ref().is_none_or(|h| {
                    h.key != *key || !matches!(h.outcome, Outcome::Pass | Outcome::Flaky)
                })
            })
        {
            return Err(ignite_core::traits::Error::Conflict(
                "the candidate's cached results changed before promotion".into(),
            ));
        }
        if full && let Some(platform) = self.canonical_platform(ctx) {
            let confirmed = self.request(
                ctx,
                ignite_core::tipround::shared::Command::Confirm {
                    commit: pin.clone(),
                    waived: self.waivers.used.clone(),
                    advisories: self.exceptions.advisories.clone(),
                    nightly: self.exceptions.nightly.clone(),
                    platform,
                    uncached: checks
                        .iter()
                        .filter(|c| !c.reuse)
                        .map(|c| c.key.clone())
                        .collect(),
                },
            )?;
            self.waivers.accept(confirmed.waiver_confirmation)?;
        }
        Ok(())
    }

    /// Reports once that `master` refused the tip, and waits on it.
    fn master_stuck(&mut self, ctx: &Context, tip: &Commit, reason: &str) -> TipOutcome {
        // Typically `master` holds a commit `staging` lacks, such as a push by hand.
        // Trying again gives the same answer, so the hub is told once.
        let name = CheckName::new("tip:move-master")
            .unwrap_or_else(|_| unreachable!("a family and a word make a check name"));
        let output = format!(
            "{} did not move to {tip}: {reason}",
            ctx.config.repository.master
        );
        self.report_stuck(ctx, tip, &name, None, &output);
        TipOutcome::Waiting {
            checks: vec![name],
            unrunnable: Vec::new(),
        }
    }

    /// An already verified tip tells us nothing new about which commits reached master.
    pub(super) fn record_verified(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        regression_passes: Vec<ResultKey>,
        listings: Listings,
        failed_descendant: Option<&Commit>,
    ) -> Result<TipOutcome> {
        self.record_prefix(
            ctx,
            tip,
            regression_passes,
            listings,
            failed_descendant,
            None,
        )
    }

    /// Records `tip` as verified with the hub and clears the waiting state.
    fn record_prefix(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        regression_passes: Vec<ResultKey>,
        listings: Listings,
        failed_descendant: Option<&Commit>,
        promoted: Option<Vec<PromotedCommit>>,
    ) -> Result<TipOutcome> {
        require_legacy(ctx)?;
        // A listing at an earlier landing says nothing of a descendant's checks.
        let listings = if failed_descendant.is_none() {
            listings
        } else {
            Listings::default()
        };
        ctx.hub.tip_promoted(&VerifiedPrefix {
            train: None,
            waiver_confirmation: promoted.as_ref().and(self.waivers.confirmation),
            promoted,
            verified: TipVerified {
                commit: tip.clone(),
                machine: ctx.machine.clone(),
                state: TipState::Verified,
                // A pass at an earlier landing cannot prove a descendant's regression fixed.
                regression_passes: Some(if failed_descendant.is_none() {
                    regression_passes
                } else {
                    Vec::new()
                }),
                regression_absences: Some(listings.absent),
                regression_listed: Some(listings.listed),
                failure: None,
                failed_descendant: failed_descendant.cloned(),
            },
        })?;
        if failed_descendant.is_none() {
            self.waiting_since.clear();
            self.flagged.clear();
        }
        Ok(TipOutcome::Verified)
    }

    /// Measure only an actual push. A missing Git object loses coverage for the ledger, never
    /// the verdict. Use the same test and harness exclusions as the landing itself.
    pub(super) fn promoted_commits(
        &self,
        ctx: &Context,
        base: &Commit,
        tip: &Commit,
    ) -> Option<Vec<PromotedCommit>> {
        let history = self.work.candidate_history(ctx, base, tip).ok()?;
        Some(Self::classify(ctx, base, tip, &history))
    }

    pub(super) fn classify(
        ctx: &Context,
        base: &Commit,
        tip: &Commit,
        history: &[Commit],
    ) -> Vec<PromotedCommit> {
        // The promoted prefix defines its own product paths. An operator can add
        // or remove the key without a daemon restart.
        let config = ctx
            .git
            .read_file(tip, "ignite.toml")
            .ok()
            .flatten()
            .and_then(|text| Config::parse("ignite.toml", &text).ok())
            .filter(|config| !config.repository.product_paths.is_empty());
        let mut previous = base;
        let mut evidence = Vec::new();
        for commit in history {
            let product = config
                .as_ref()
                .and_then(|config| is_product(ctx, config, previous, commit));
            evidence.push(PromotedCommit {
                commit: commit.clone(),
                product,
            });
            previous = commit;
        }
        evidence
    }
}

fn is_product(ctx: &Context, config: &Config, previous: &Commit, commit: &Commit) -> Option<bool> {
    let subject = ctx.git.subject(&ctx.repo, commit).ok()?;
    let kind = subject.split([':', '(', '!']).next()?;
    if matches!(kind, "style" | "test" | "docs" | "chore" | "revert") {
        return Some(false);
    }
    let repo = &config.repository;
    let files = ctx
        .git
        .changed(previous, commit)
        .ok()?
        .into_iter()
        .filter(|path| {
            repo.product_paths
                .iter()
                .any(|pattern| ignite_core::inputs::path_matches(pattern, path))
                && !std::path::Path::new(path)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
                && !config
                    .express
                    .as_ref()
                    .is_some_and(|e| e.covers(std::slice::from_ref(path)))
                && !repo
                    .test_paths
                    .iter()
                    .chain(&repo.harness_paths)
                    .any(|pattern| ignite_core::inputs::path_matches(pattern, path))
        })
        .collect::<Vec<_>>();
    if files.is_empty() {
        return Some(false);
    }
    let tests = ctx.git.test_only_files(previous, commit, &files).ok()?;
    Some(files.iter().any(|file| !tests.contains(file)))
}

fn require_legacy(ctx: &Context) -> Result<()> {
    if ctx.config.effective_train().is_some() {
        return Err(ignite_core::traits::Error::Conflict(
            "only the sealed train can advance master or record a prefix".into(),
        ));
    }
    Ok(())
}
