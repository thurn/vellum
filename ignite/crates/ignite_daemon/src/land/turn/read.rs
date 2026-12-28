//! Whether the last recheck of a landing still answers the next one.

use std::collections::{HashMap, HashSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::time::Timestamp;

use super::super::env::CheckVerdict;
use super::super::possibly_fixed::Doubted;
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

/// When the checks of a landing's rechecks were done, and what the next recheck still owes.
#[derive(Default)]
pub(super) struct Owes {
    /// For each check, how many seconds after its last recheck began it was done.
    pub(super) took: HashMap<CheckName, f64>,
    /// Whether some checks have never been timed, because no recheck has run to its end.
    untimed: bool,
    /// Whether only the landing's first recheck has been timed, and its checks had begun. Its time
    /// includes builds that the next one finds done.
    pub(super) only_first: bool,
    /// The longest of those times among the checks without a verdict at the newest tip, once
    /// [`Turns::weigh`] has looked. Checks of families that share no build run at once, so the
    /// recheck takes as long as its slowest check.
    seconds: Option<f64>,
}

impl Owes {
    pub(super) fn seconds(&self) -> Option<f64> {
        self.seconds
    }

    /// Notes that a recheck ran to its end, so that each of its checks is timed.
    pub(super) fn complete(&mut self) {
        self.untimed = false;
    }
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

    /// The turns of a landing by verdict that began at `began`, whose gate has just passed.
    pub(in crate::land) fn by_verdict(doubted: Doubted, began: Timestamp) -> Turns {
        Turns {
            doubted,
            landing_began: Some(began),
            ..Turns::default()
        }
    }

    pub(in crate::land) fn forget_reads(&mut self) {
        self.read = None;
        self.owes.seconds = None;
    }

    /// Notes that a recheck was ended after `seconds`. The checks that it did not finish take at
    /// least that long.
    pub(super) fn unfinished(&mut self, seconds: f64) {
        self.owes.untimed |= self.recheck_s.is_none();
        for (check, took) in &mut self.owes.took {
            if !self.verdicts.contains_key(check) {
                *took = took.max(seconds);
            }
        }
    }

    /// Forgets how long `checks` took, because a ticket for their failure on `staging` answers for
    /// them and they do not run on the replay.
    pub(in crate::land) fn forget_times<'a>(
        &mut self,
        checks: impl Iterator<Item = &'a CheckName>,
    ) {
        let mut any = false;
        for check in checks {
            any |= self.owes.took.remove(check).is_some();
        }
        if !any {
            return;
        }
        let rest = self.owes.took.values().copied().reduce(f64::max);
        self.recheck_s = Some(rest.unwrap_or(0.0));
        if rest.is_none() {
            self.outlasted = false;
            self.cut_off = false;
        }
    }

    /// Notes that no later pass runs `checks`, which the gate had left to the replay and which are
    /// now cleared. The time they took then says nothing about the next recheck: when nothing
    /// else is owed, the next pass only pushes, and may keep the lease for that. On December 27,
    /// 2026 passes were refused a turn for the 271 seconds of checks that had cost them the tip.
    pub(in crate::land) fn settled<'a>(&mut self, checks: impl Iterator<Item = &'a CheckName>) {
        let mut any = false;
        for check in checks {
            any = true;
            self.owes.took.remove(check);
            self.verdicts.remove(check);
        }
        if !any {
            return;
        }
        let rest = self.owes.took.values().copied().reduce(f64::max);
        self.recheck_s = Some(rest.unwrap_or(0.0));
        if rest.is_none() {
            self.outlasted = false;
            self.cut_off = false;
        }
    }

    /// Finds what the next recheck has to run. The checks whose inputs `staging` has changed since
    /// they passed take as long as the last time. The others are answered by the verdicts kept.
    /// Without a kept tree the builds are gone too, so then nothing is known.
    ///
    /// Also decides again whether the last complete recheck answers the next one, because `staging`
    /// has changed nothing that it read. The next pass may then be a turn however long that recheck
    /// took. If it has more to run after all, the turn still ends at its limit.
    ///
    /// At 6:09 PM Pacific on December 26, 2026, a landing lost the tip after a recheck of 611
    /// seconds. It was denied a turn because of that time, and lost the next two passes as well.
    pub(in crate::land) fn weigh(&mut self, ctx: &Context) {
        let kept = self.kept.is_some();
        let tip = ctx.git.known_tip(&ctx.config.repository.staging);
        self.owes.seconds = None;
        if kept
            && !self.owes.untimed
            && let Ok(tip) = &tip
        {
            self.drop_changed(ctx, tip);
            let (verdicts, took) = (&self.verdicts, &self.owes.took);
            let owed = took.iter().filter(|(c, _)| !verdicts.contains_key(*c));
            self.owes.seconds = owed.map(|(_, seconds)| *seconds).reduce(f64::max);
        }
        let Some(read) = &mut self.read else { return };
        let landed = tip.and_then(|tip| ctx.git.changed(&read.onto, &tip));
        // Without a known input nothing says what the next recheck runs.
        read.holds = kept
            && !read.paths.is_empty()
            && landed.is_ok_and(|landed| !touches(&landed, &read.paths));
    }

    /// Notes that a complete recheck has just ended, which [`Turns::weigh`] has not weighed yet.
    pub(super) fn read_again(&mut self) {
        self.owes.seconds = None;
        if let Some(read) = &mut self.read {
            read.holds = false;
        }
    }

    /// Preserves every passing verdict in `verdicts` whose inputs are known so consecutive passes
    /// can reuse compiled check results when `staging` does not touch those inputs. Also keeps how
    /// long each check took, in a part of the recheck that began `before_s` seconds into it.
    pub(in crate::land) fn remember_verdicts(
        &mut self,
        onto: &Commit,
        verdicts: &[CheckVerdict],
        before_s: f64,
    ) {
        for verdict in verdicts {
            if verdict.outcome != Outcome::Incomplete {
                let seconds = before_s + verdict.took_ms as f64 / 1000.0;
                self.owes.took.insert(verdict.check.clone(), seconds);
            }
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
        self.drop_changed(ctx, onto);
        self.verdicts
            .iter()
            .map(|(check, saved)| (check.clone(), saved.verdict.clone()))
            .collect()
    }

    /// Drops the preserved verdicts whose inputs `staging` has changed by `onto`.
    fn drop_changed(&mut self, ctx: &Context, onto: &Commit) {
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
