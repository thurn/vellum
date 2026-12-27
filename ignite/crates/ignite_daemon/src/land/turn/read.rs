//! Whether the last recheck of a landing still answers the next one.

use std::collections::{HashMap, HashSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;

use super::super::env::CheckVerdict;
use super::super::stale::touches;
use super::Turns;
use crate::server::Context;

/// A passing replay verdict kept across consecutive passes of one landing, with the `staging`
/// commit it was replayed onto and the paths it read.
pub(super) struct SavedVerdict {
    onto: Commit,
    inputs: HashSet<String>,
    verdict: CheckVerdict,
}

/// What the checks of a complete recheck read, all of which passed.
pub(super) struct Read {
    onto: Commit,
    paths: HashSet<String>,
    /// Whether `staging` has changed none of it since `onto`, so that the next recheck finds its
    /// results in the cache (see [`Turns::weigh`]).
    holds: bool,
}

impl Turns {
    /// Keeps what a recheck onto the `staging` commit `onto` read, when its checks have passed. A
    /// recheck in two parts notes each.
    pub(in crate::land) fn note_reads(&mut self, onto: &Commit, reads: HashSet<String>) {
        match &mut self.read {
            Some(read) if read.onto == *onto => read.paths.extend(reads),
            read => {
                *read = Some(Read {
                    onto: onto.clone(),
                    paths: reads,
                    holds: false,
                });
            }
        }
    }

    /// Whether the last complete recheck answers the next one.
    pub(super) fn answered(&self) -> bool {
        self.read.as_ref().is_some_and(|read| read.holds)
    }

    pub(in crate::land) fn forget_reads(&mut self) {
        self.read = None;
    }

    /// Decides again whether the last complete recheck answers the next one, because `staging` has
    /// changed nothing that it read. The next pass may then be a turn however long that recheck
    /// took. If it has more to run after all, the turn still ends at its limit.
    ///
    /// At 6:09 PM Pacific on December 26, 2026, a landing lost the tip after a recheck of 611
    /// seconds. It was denied a turn because of that time, and lost the next two passes as well.
    pub(in crate::land) fn weigh(&mut self, ctx: &Context) {
        let kept = self.kept.is_some();
        let Some(read) = &mut self.read else { return };
        let staging = &ctx.config.repository.staging;
        let landed = ctx.git.known_tip(staging);
        let landed = landed.and_then(|tip| ctx.git.changed(&read.onto, &tip));
        // Without a known input nothing says what the next recheck runs.
        read.holds = kept
            && !read.paths.is_empty()
            && landed.is_ok_and(|landed| !touches(&landed, &read.paths));
    }

    /// Notes that a complete recheck has just ended, which [`Turns::weigh`] has not weighed yet.
    pub(super) fn read_again(&mut self) {
        if let Some(read) = &mut self.read {
            read.holds = false;
        }
    }

    /// Preserves every passing verdict in `verdicts` whose inputs are known so consecutive passes
    /// can reuse compiled check results when `staging` does not touch those inputs.
    pub(in crate::land) fn remember_verdicts(&mut self, onto: &Commit, verdicts: &[CheckVerdict]) {
        for verdict in verdicts {
            if verdict.outcome != Outcome::Pass || verdict.inputs.is_empty() {
                continue;
            }
            let inputs: HashSet<String> = verdict.inputs.iter().cloned().collect();
            self.verdicts.insert(
                verdict.check.clone(),
                SavedVerdict {
                    onto: onto.clone(),
                    inputs,
                    verdict: verdict.clone(),
                },
            );
        }
    }

    /// Returns the preserved passing verdicts whose inputs have not changed on `staging` between
    /// the pass that produced them and `onto`, evicting any whose inputs moved.
    pub(in crate::land) fn valid_verdicts(
        &mut self,
        ctx: &Context,
        onto: &Commit,
    ) -> HashMap<CheckName, CheckVerdict> {
        if self.verdicts.is_empty() {
            return HashMap::new();
        }
        let mut diffs: HashMap<Commit, Option<Vec<String>>> = HashMap::new();
        self.verdicts.retain(|_, saved| {
            if saved.onto == *onto {
                return true;
            }
            let landed = diffs
                .entry(saved.onto.clone())
                .or_insert_with(|| ctx.git.changed(&saved.onto, onto).ok());
            landed
                .as_ref()
                .is_some_and(|paths| !touches(paths, &saved.inputs))
        });
        self.verdicts
            .iter()
            .map(|(check, saved)| (check.clone(), saved.verdict.clone()))
            .collect()
    }
}

/// Merges valid reused passing verdicts that `orig_checks` or `families` requested into `verdicts`,
/// adding their inputs to `reads` so the next pass's `Turns::weigh` still sees every dependency.
pub(in crate::land) fn merge_reused(
    reused: &HashMap<CheckName, CheckVerdict>,
    orig_checks: &[CheckName],
    families: &[String],
    verdicts: &mut Vec<CheckVerdict>,
    reads: &mut HashSet<String>,
) {
    for verdict in reused.values() {
        let wanted = orig_checks.contains(&verdict.check)
            || families
                .iter()
                .any(|family| family == verdict.check.family());
        if wanted && !verdicts.iter().any(|v| v.check == verdict.check) {
            reads.extend(verdict.inputs.iter().cloned());
            verdicts.push(verdict.clone());
        }
    }
}
