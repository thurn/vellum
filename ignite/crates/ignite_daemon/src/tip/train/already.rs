//! Whether `staging` already has what a release train's repair does, though the repair conflicts
//! with it.
//!
//! A conflict used to become an adaptation ticket at once. The train's join with `staging` waits
//! for that ticket for 20 minutes, and the next train ships only once it has landed. On December
//! 24, 2026 train 35's adaptation closed with nothing changed, because `staging` had fixed the
//! same four tests in another way.

use ignite_core::ids::Commit;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::{Append, Disposition, Operation};
use ignite_core::traits::{Error, Rebase, Result};

use super::propagate::{Gated, Refusal, finish_propagate};
use super::watch::unless_ended;
use super::{Claim, candidate, remote, require_running};
use crate::server::Context;
use crate::tip::{TipOutcome, TipVerifier};

/// How long the checks may run before the adaptation is filed without their answer. Its worker
/// waits for them.
const LIMIT_S: f64 = 15.0 * 60.0;

enum Ended {
    /// The train needs this machine, or moved to the commit.
    Train(Commit),
    Late,
}

/// Why a repair that conflicts in `files` needs an adaptation.
pub(super) fn conflicted(files: &[String]) -> String {
    format!("The patch conflicted in {}.", files.join(", "))
}

impl TipVerifier {
    /// Settles the staging copy of `repair` when it conflicts with the tip, or `None` when it
    /// applies. This pushes nothing, so it takes no `staging` lease.
    pub(super) fn copy_conflict(
        &self,
        ctx: &Context,
        claim: &Claim,
        repair: &Append,
        decision: &Disposition,
    ) -> Result<Option<TipOutcome>> {
        let staging = &ctx.config.repository.staging;
        let head = &repair.target.pin.head;
        let train = remote(ctx)?;
        let tip = ctx.git.tip(staging)?;
        let replay = ctx
            .git
            .replay_range(&ctx.repo, &tip, head, &repair.work.commits)?;
        let Rebase::Conflict { files } = replay else {
            return Ok(None);
        };
        let settled = match self.settle_conflict(ctx, claim, repair, &tip, files, decision) {
            Ok(settled) => settled,
            Err(by) => return Ok(Some(TipOutcome::Superseded { by })),
        };
        require_running()?;
        self.require_machine_on()?;
        candidate::require_current_policy(ctx)?;
        // Landings may have moved `staging` on from `tip`. They pass a gate of their own, so what
        // `tip` has still holds.
        if remote(ctx)? != train || !ctx.git.is_ancestor(&tip, &ctx.git.tip(staging)?)? {
            return Err(Error::Conflict(
                "the staging or train history changed".into(),
            ));
        }
        let operation = Operation::Propagate(decision.source.clone());
        claim
            .with_lease(ctx, |lease| {
                finish_propagate(ctx, lease, operation, staging, tip, settled)
            })
            .map(Some)
    }

    /// Settles a repair that conflicts in `files` with `tip`, the tip of `staging`: as already
    /// there when `tip` passes every check the repair fixed and has every file it added, and as
    /// refused otherwise. The refusal says what `tip` lacks. The error is the train's head, when
    /// the train needs this machine first.
    fn settle_conflict(
        &self,
        ctx: &Context,
        claim: &Claim,
        repair: &Append,
        tip: &Commit,
        files: Vec<String>,
        decision: &Disposition,
    ) -> std::result::Result<std::result::Result<Gated, Refusal>, Commit> {
        let began = ctx.clock.now();
        let judged = unless_ended(
            "the checks of a repair that conflicts with staging",
            |asked| {
                if ctx.clock.now().seconds_since(began) >= LIMIT_S {
                    return Some((Ended::Late, "they took too long"));
                }
                self.train_takes(ctx, claim, asked, |_| false)
                    .map(|(head, why)| (Ended::Train(head), why))
            },
            || self.already_repaired(ctx, repair, tip, &decision.evidence),
        );
        let lacks = match judged {
            Ok(Ok(Ok(passes))) => {
                return Ok(Ok(Gated {
                    target: tip.clone(),
                    displaced: Vec::new(),
                    passes,
                }));
            }
            Ok(Ok(Err(lacks))) => lacks,
            Err(Ended::Train(by)) => return Err(by),
            // The checks gave no answer, so the ticket's worker finds out.
            Ok(Err(_)) | Err(Ended::Late) => String::new(),
        };
        Ok(Err(Refusal {
            reason: format!("{}{lacks}", conflicted(&files)),
            conflicts: Some(files),
        }))
    }

    /// The passes at `tip` of every check in `failures`, or what `tip` lacks of the repair.
    fn already_repaired(
        &self,
        ctx: &Context,
        repair: &Append,
        tip: &Commit,
        failures: &[ResultKey],
    ) -> Result<std::result::Result<Vec<ResultKey>, String>> {
        if failures.is_empty() {
            return Ok(Err(String::new()));
        }
        // Passing checks do not show that a file is missing, such as a card that the repair added.
        let end = repair.work.commits.last().expect("confirmed range");
        let mut missing = Vec::new();
        for path in ctx.git.changed(&repair.target.pin.head, end)? {
            if ctx.git.read_file(end, &path)?.is_some() && ctx.git.read_file(tip, &path)?.is_none()
            {
                missing.push(path);
            }
        }
        if !missing.is_empty() {
            return Ok(Err(format!(
                " Staging does not have {}, which the repair changed.",
                missing.join(", ")
            )));
        }
        let needed: Vec<_> = failures.iter().map(|key| key.check.clone()).collect();
        let listing = self.undo_checks(ctx, tip, &needed)?;
        let mut names = Vec::new();
        let mut keys = Vec::new();
        for failed in failures {
            let Some(check) = listing.checks.iter().find(|c| {
                c.runnable && c.check == failed.check && c.key.platform == failed.platform
            }) else {
                return Ok(Err(format!(
                    " The verifier could not run {} on staging, which the repair fixed.",
                    failed.check
                )));
            };
            if !names.contains(&check.check) {
                names.push(check.check.clone());
                keys.push(check.key.clone());
            }
        }
        let runs = self.try_probe(ctx, tip, &names, true)?;
        require_running()?;
        let (passed, failing): (Vec<_>, Vec<_>) = keys.into_iter().partition(|key| {
            runs.iter().any(|r| {
                r.check == key.check
                    && r.outcome == Outcome::Pass
                    && r.input_hash.as_ref() == Some(&key.hash)
            })
        });
        if failing.is_empty() {
            return Ok(Ok(passed));
        }
        let list = |keys: &[ResultKey]| {
            keys.iter()
                .map(|key| key.check.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        };
        let already = if passed.is_empty() {
            String::new()
        } else {
            format!(
                " These already pass there, so leave their part out: {}.",
                list(&passed)
            )
        };
        Ok(Err(format!(
            " Of the checks that the repair fixed, these do not pass on staging at {tip}: \
             {}.{already}",
            list(&failing)
        )))
    }
}
