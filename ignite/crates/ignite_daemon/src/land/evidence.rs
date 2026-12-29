//! Refusing a landing for its own failure without building `staging` (see "Comparing a failure
//! with staging once" in `docs/ignite.md`).
//!
//! In the 24 hours to 1:15 PM Pacific on 2026-12-24, landings spent 723 minutes building
//! `staging`. Of 73 such builds over 30 seconds that morning, 44 only showed that the check passes
//! there, so that the change was at fault. The hub often knew that already, from a tip round or
//! the gate of a landed change.
//!
//! A pass before the base can predate the commit that broke the check. Compare those failures
//! in the same command. Only a pass at the base itself can refuse the landing without a build.
//! The hub remembers that refusal so a retry can still demand a comparison.

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{KnownCheck, StagingPass};
use ignite_core::shutdown::local_text;
use ignite_core::time::pacific_offset_minutes;

use super::comparison::Compared;
use super::short;
use crate::checks::GateRun;
use crate::server::Context;

/// Which earlier passes on `staging` say that a failure is the change's.
#[derive(Clone, Copy)]
pub(super) enum Passes<'a> {
    /// None: `staging` was already seen failing the check.
    Ignored,
    /// One at the commit compared.
    AtBase,
    /// One at a commit landed after this one, the base of a gate that did not fail the check. A
    /// failure on the replay came with the commits since, so an older pass says nothing.
    After(&'a Commit),
}

/// A failing check that passed on `staging`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PassedBefore {
    pub check: CheckName,
    pub pass: StagingPass,
}

impl PassedBefore {
    /// Where and when the check passed, as `at 1a2b3c4 (Thu Dec 24 1:08 PM Pacific)`.
    pub(super) fn place(&self) -> String {
        let StagingPass { commit, at, .. } = &self.pass;
        let time = local_text(*at, pacific_offset_minutes(*at));
        format!("at {} ({time} Pacific)", short(commit))
    }
}

/// What the worker of a landing refused this way does next.
pub(super) const NEXT: &str = "fix the failure in your tree, commit and run ignite land again, \
     without a rebase. If your change cannot have caused it, run ignite land again as it is: that \
     landing runs the check on staging";

impl Passes<'_> {
    /// Those of `rows`, the checks a landing would now run at `onto`, that such a pass answers.
    /// None when an earlier landing of the ticket was refused this way for one of them: this one
    /// builds `staging` for that check, so it compares them all.
    pub(super) fn among(
        self,
        ctx: &Context,
        onto: &Commit,
        rows: &[KnownCheck],
    ) -> Vec<PassedBefore> {
        if rows.iter().any(|row| row.refused) {
            return Vec::new();
        }
        let within = |a: &Commit, b: &Commit| ctx.git.is_ancestor(a, b).unwrap_or(false);
        let counts = |pass: &StagingPass| {
            pass.ran_on() == onto
                && within(&pass.commit, onto)
                && match self {
                    Passes::Ignored => false,
                    Passes::AtBase => true,
                    Passes::After(base) => pass.ran_on() != base && within(base, pass.ran_on()),
                }
        };
        rows.iter()
            .filter(|row| !row.disputed)
            .filter_map(|row| {
                let pass = row.passes.iter().find(|pass| counts(pass))?;
                Some(PassedBefore {
                    check: row.check.clone(),
                    pass: pass.clone(),
                })
            })
            .collect()
    }
}

/// Makes `gated` the refusal of a landing for the checks of `compared.passed`. `failed` are all
/// the checks it still answers for.
pub(super) fn refuse(gated: &mut GateRun, failed: &[CheckName], compared: &Compared) {
    let passed = &compared.passed;
    let mut said: Vec<String> = passed
        .iter()
        .map(|p| {
            format!(
                "{} passed on staging {}, so the failure is this change's",
                p.check,
                p.place()
            )
        })
        .collect();
    said.push("staging was not built to compare it".to_owned());
    for check in failed {
        if passed.iter().any(|p| p.check == *check) {
            continue;
        }
        let ran = compared.verdicts.iter().find(|v| v.check == *check);
        said.push(match ran {
            Some(verdict) if verdict.absent => {
                format!("{check} is new or renamed in this change, so its failure is its own")
            }
            Some(verdict) if verdict.outcome == Outcome::Fail => {
                format!("{check} fails on staging too")
            }
            Some(_) => format!("{check} passes on staging, so its failure is this change's too"),
            None => format!("{check} was not compared, because the landing is refused anyway"),
        });
    }
    gated.passes_at_base = passed.iter().map(|p| p.check.clone()).collect();
    gated.base = Some(said.join(". "));
    gated.not_compared = true;
}
