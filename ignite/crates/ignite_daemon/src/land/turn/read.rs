//! Whether the last recheck of a landing still answers the next one.

use std::collections::{HashMap, HashSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;

use super::super::env::{CheckVerdict, LandGate};
use super::super::possibly_fixed::Doubted;
use super::super::stale::touches;
use super::Turns;
use crate::checks::CheckRun;
use crate::server::Context;

/// A passing replay verdict kept across consecutive passes of one landing, with the `staging`
/// commit it was replayed onto and the paths it read.
pub(super) struct SavedVerdict {
    onto: Commit,
    inputs: HashSet<String>,
    verdict: CheckVerdict,
    /// The key it passed under, for a switched-off check that the ticket holds.
    key: Option<ResultKey>,
}

/// When the checks of a landing's rechecks were done, and what the next recheck still owes.
#[derive(Default)]
pub(super) struct Owes {
    /// For each check, how many seconds after its last recheck began it was done.
    pub(super) took: HashMap<CheckName, f64>,
    /// The same for the switched-off checks that the ticket holds. They run before the others,
    /// whose times do not include theirs.
    pub(super) held: HashMap<CheckName, f64>,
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
    /// How long the timed checks take of which `owed` is true: the held ones, then the others.
    /// None when there is no such check.
    fn longest(&self, owed: impl Fn(&CheckName) -> bool) -> Option<f64> {
        let of = |took: &HashMap<CheckName, f64>| {
            let owed = took.iter().filter(|(check, _)| owed(check));
            owed.map(|(_, seconds)| *seconds).reduce(f64::max)
        };
        match (of(&self.held), of(&self.took)) {
            (Some(held), Some(others)) => Some(held + others),
            (held, others) => held.or(others),
        }
    }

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
    /// How many seconds the next recheck is expected to take, as the landing tells the hub
    /// when it asks for a turn. None without a measure to go by: before a recheck has run to its
    /// end, when the time of one that was ended is only the least it takes, after a turn that was
    /// cut off, or once the landing has given its tree up, so that the next recheck builds again.
    pub(in crate::land) fn estimate(&self) -> Option<f64> {
        let measured =
            (self.answered() || !(self.outlasted || self.owes.untimed)) && !self.kept.gave_up();
        measured.then(|| self.recheck_needs()).flatten()
    }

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
            ahead: super::ahead::Runs::allowed(),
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
        for (check, took) in self.owes.took.iter_mut().chain(&mut self.owes.held) {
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
        let rest = self.owes.longest(|_| true);
        self.recheck_s = Some(rest.unwrap_or(0.0));
        if rest.is_none() {
            self.outlasted = false;
            self.cut_off = false;
        }
    }

    /// Takes the checks of `cleared` out of `left`, which the gate had left to the replay, so
    /// that no later pass runs them for that. The time they took then says nothing about the next
    /// recheck: when nothing else is owed, the next pass only pushes, and may keep the lease for
    /// that. On December 27, 2026 passes were refused a turn for the 271 seconds of checks that
    /// had cost them the tip.
    ///
    /// A pass that ended early is not `ready`. While it leaves a check in `left`, what its
    /// recheck was timed at stands, because that check may never have finished.
    pub(in crate::land) fn settled(
        &mut self,
        left: &mut Vec<CheckName>,
        cleared: &[CheckName],
        ready: bool,
    ) {
        let mut any = false;
        left.retain(|check| {
            let settled = cleared.contains(check);
            if settled {
                any = true;
                self.owes.took.remove(check);
                self.verdicts.remove(check);
            }
            !settled
        });
        if !any || !(ready || left.is_empty()) {
            return;
        }
        let rest = self.owes.longest(|_| true);
        // Checks that the next recheck owes and that never ran have no time to go by.
        let untimed = rest.is_none() && self.owes.untimed;
        self.recheck_s = (!untimed).then(|| rest.unwrap_or(0.0));
        if rest.is_none() {
            self.outlasted = false;
            self.cut_off = false;
        }
    }

    /// Notes that a pass ended before some checks of its recheck began, so nothing says how long
    /// they take.
    pub(in crate::land) fn owes_untimed(&mut self) {
        self.owes.untimed = true;
    }

    /// Notes that `passed` passed in a run ahead of the turn and count on any tip.
    pub(in crate::land) fn cleared_ahead(&mut self, passed: Vec<CheckName>) {
        self.cleared_ahead.extend(passed);
    }

    /// Whether `check` passed in a run ahead of the turn and counts on any tip.
    pub(in crate::land) fn is_cleared_ahead(&self, check: &CheckName) -> bool {
        self.cleared_ahead.contains(check)
    }

    /// Takes the checks that the runs ahead of the turn cleared out of `left` (see
    /// [`Turns::settled`]).
    pub(in crate::land) fn settle_ahead(&mut self, left: &mut Vec<CheckName>) {
        let cleared = std::mem::take(&mut self.cleared_ahead);
        self.settled(left, &cleared, false);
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
    pub(in crate::land) fn weigh(&mut self, ctx: &Context, gate: &dyn LandGate) {
        let kept = self.kept.is_some();
        let tip = ctx.git.known_tip(&ctx.config.repository.staging);
        self.owes.seconds = None;
        if kept
            && !self.owes.untimed
            && let Ok(tip) = &tip
        {
            self.drop_changed(ctx, gate, tip);
            let verdicts = &self.verdicts;
            self.owes.seconds = self.owes.longest(|check| !verdicts.contains_key(check));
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
                    key: None,
                },
            );
        }
    }

    /// Preserves each pass of `held`, the run of the switched-off checks the ticket holds, with
    /// its key. The run ended `seconds` into the recheck.
    ///
    /// Until December 28, 2026 every pass of a landing ran these checks again. The result cache
    /// answered those whose inputs had not moved, but only once their family was listed, which
    /// builds its programs at the new commit.
    pub(in crate::land) fn remember_held(&mut self, onto: &Commit, held: &CheckRun, seconds: f64) {
        for key in &held.passed_keys {
            self.owes.held.insert(key.check.clone(), seconds);
            let Some(hashed) = held.verified_inputs.get(&key.check) else {
                continue;
            };
            let inputs: Vec<String> = hashed.paths.iter().map(|(path, _)| path.clone()).collect();
            if inputs.is_empty() {
                continue;
            }
            let verdict = CheckVerdict {
                check: key.check.clone(),
                outcome: Outcome::Pass,
                absent: false,
                failed_key: None,
                platform: key.platform,
                inputs: inputs.clone(),
                comparison_patterns: None,
                output: String::new(),
                build_failed: false,
                compile_errors: std::collections::BTreeSet::new(),
                seen_at: None,
                took_ms: (seconds * 1000.0) as u64,
            };
            let saved = SavedVerdict {
                onto: onto.clone(),
                inputs: inputs.into_iter().collect(),
                verdict,
                key: Some(key.clone()),
            };
            self.verdicts.insert(key.check.clone(), saved);
        }
    }

    /// The keys under which those of `held` passed on an earlier replay that still answers for
    /// them. Ask after [`Turns::valid_verdicts`], which drops the others.
    pub(in crate::land) fn proven(&self, held: &[CheckName]) -> Vec<ResultKey> {
        held.iter()
            .filter_map(|check| self.verdicts.get(check)?.key.clone())
            .collect()
    }

    /// Returns the preserved passing verdicts whose inputs have not changed on `staging` between
    /// the pass that produced them and `onto`, evicting any whose inputs moved.
    pub(in crate::land) fn valid_verdicts(
        &mut self,
        ctx: &Context,
        gate: &dyn LandGate,
        onto: &Commit,
    ) -> HashMap<CheckName, CheckVerdict> {
        self.drop_changed(ctx, gate, onto);
        self.verdicts
            .iter()
            .map(|(check, saved)| (check.clone(), saved.verdict.clone()))
            .collect()
    }

    /// Drops the preserved verdicts whose inputs `staging` has changed by `onto`, and those whose
    /// key the commits since may have changed in another way ([`LandGate::may_rekey`]).
    fn drop_changed(&mut self, ctx: &Context, gate: &dyn LandGate, onto: &Commit) {
        let mut diffs: HashMap<Commit, Option<Vec<String>>> = HashMap::new();
        let mut rekeyed = false;
        self.verdicts.retain(|check, saved| {
            if saved.onto == *onto {
                return true;
            }
            let landed = diffs
                .entry(saved.onto.clone())
                .or_insert_with(|| ctx.git.changed(&saved.onto, onto).ok());
            let Some(landed) = landed else { return false };
            if touches(landed, &saved.inputs) {
                return false;
            }
            let other = gate.may_rekey(ctx, check, landed);
            rekeyed |= other;
            !other
        });
        if rekeyed {
            // The paths that the last recheck read do not show that this check runs again.
            self.read = None;
        }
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
