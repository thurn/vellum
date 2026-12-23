//! Which listed checks a train generation must pass. Its obligations are the forced checks, the
//! checks kept from its earlier rounds and generations, and the best-valued other checks that fit
//! in what is left of the round's budget after the kept ones. The budget is `[train]
//! verify_minutes` of the roster's wall time, or the time left before `[train] deadline_minutes`
//! if less, charged in elapsed time (see `spent`), each
//! check with its part of its batch's start-up (see `with_startup`). Every other listed check is deferred: it never
//! holds the train, the hub records it, and it runs after `master` moves.
//!
//! A check of a family whose `stage` leaves it to the sweep after `master` moves is never taken
//! by value or as a displaced catch or witness. It is required only when it is protected by name,
//! failed earlier in the train, or a landing in the train edits it or fixes its regression. On
//! December 23 a displaced catch made train 31 run one such benchmark, which held every core of
//! the tip reserve for 16 minutes while eight families waited.
//!
//! A protected check is forced only when `[rules] protected` names the check itself. An entry
//! that names a family keeps upkeep from switching its checks off, but it does not force them:
//! on release train 8 the family entries `oracle` and `native-app` made all 25,088 `oracle`
//! checks and every `native-app` check required, outside the budget, and they took 19 of the
//! first generation's 108 minutes. Their checks now compete for the budget by value like any
//! other check.
//!
//! Past the deadline, the train ships what it has proved, and the obligations are chosen without
//! scoring any check (see `late`).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::score::BILLIONS_PER_CPU_SECOND;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::Evidence;

use super::super::admission::Scores;
use super::super::families::FamilyBatches;
use super::super::{FamilyFilter, ListingPhase, TipCheck, TipSet, TipVerifier};
use super::spent;
use crate::checks::plan::class_rates;
use crate::server::Context;

/// One listed check as the selection sees it.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::tip) struct Candidate<'a> {
    pub check: &'a CheckName,
    /// Required whatever the budget, and not charged to it.
    pub forced: bool,
    /// An obligation of an earlier round or generation of this train. It stays required, because
    /// the hub never lets a generation's obligations shrink, and its cost is charged to the
    /// budget before any other check is taken. Charging nothing for it let each round spend the
    /// whole budget again: train 5's macOS forced count grew from 25,373 to 187,826 to 302,569
    /// over three rounds, until every listed check was required.
    pub kept: bool,
    /// Deferred whatever its value, unless forced: its family runs after `master` moves, or it
    /// fails on `master` with an open regression ticket whose fix the train does not carry. A
    /// failure already filed must not hold the train (see `after`).
    pub never_by_value: bool,
    pub value: f64,
    /// Its cost in billions of instructions.
    pub billions: f64,
}

/// Whether each candidate is an obligation. The forced and kept ones are, and the kept ones that
/// are not forced spend `budget` billions first. The others, except the failing ones and those
/// that run after `master` moves, are taken in descending value, ties by check name, until the
/// next one would pass what is left.
pub(in crate::tip) fn obligations(candidates: &[Candidate<'_>], budget: f64) -> Vec<bool> {
    let mut keep: Vec<bool> = candidates.iter().map(|c| c.forced || c.kept).collect();
    let mut spent: f64 = candidates
        .iter()
        .filter(|c| c.kept && !c.forced)
        .map(|c| c.billions)
        .sum();
    let mut order: Vec<usize> = (0..candidates.len())
        .filter(|&i| {
            let c = &candidates[i];
            !c.forced && !c.kept && !c.never_by_value
        })
        .collect();
    order.sort_by(|&a, &b| {
        let (a, b) = (&candidates[a], &candidates[b]);
        b.value
            .total_cmp(&a.value)
            .then_with(|| a.check.cmp(b.check))
    });
    for i in order {
        let cost = candidates[i].billions;
        if spent + cost > budget {
            break;
        }
        spent += cost;
        keep[i] = true;
    }
    keep
}

/// A check's cost in billions of instructions: its share, its own median, or, with no record
/// of its own, its family's median, plus its part of the start-up of the batch it runs in (see
/// [`with_startup`]). A check the hub knows nothing of costs one CPU second.
pub(in crate::tip) fn billions(
    scores: &Scores,
    check: &TipCheck,
    families: &HashMap<&str, FamilyCosts>,
    claim_seconds: f64,
) -> f64 {
    let rate = BILLIONS_PER_CPU_SECOND;
    let record = scores.record(&check.check);
    let family = families.get(check.family.as_str());
    let cost = record.map(|record| {
        record.share.map_or_else(
            || {
                record
                    .history
                    .as_ref()
                    .map_or(record.family_median_cost, |h| h.median_cost)
                    .billions(rate)
            },
            |share| share.seconds * rate,
        )
    });
    let cost = cost.or_else(|| family.map(|f| f.median));
    let cost = cost.filter(|c| *c > 0.0).unwrap_or(rate);
    let startup = record
        .map(|r| r.family_startup.billions(rate))
        .or_else(|| family.map(|f| f.startup))
        .unwrap_or(0.0);
    with_startup(cost, startup, claim_seconds)
}

/// `cost` billions plus the check's part of its batch's start-up of `startup` billions.
///
/// Tip verification cuts a family into batches of `[tip] claim_seconds` CPU seconds, less the
/// family's start-up and never less than half the claim (as the hub's `POST /tips/costs` does),
/// and each batch is one command that pays the start-up again. A check's recorded cost has the
/// start-up taken out, and its share spreads one start-up over every check the family lists, so
/// a family of cheap checks looked almost free: train 7's first generation took 154,497 of its
/// 282,985 interface checks within a 60-minute budget, and needed about 2 hours 35 minutes. Each
/// check now pays the start-up in proportion to the part of a batch it fills, and a check that
/// fills a batch alone pays all of it.
pub(in crate::tip) fn with_startup(cost: f64, startup: f64, claim_seconds: f64) -> f64 {
    if startup <= 0.0 || claim_seconds <= 0.0 {
        return cost;
    }
    let rate = BILLIONS_PER_CPU_SECOND;
    let batch = (claim_seconds - startup / rate).max(claim_seconds / 2.0) * rate;
    cost + startup * (cost / batch).min(1.0)
}

/// What a family's check costs when the hub has no record of it, and what one of its commands
/// costs to start, both in billions.
pub(in crate::tip) struct FamilyCosts {
    median: f64,
    startup: f64,
}

/// Each family's median cost and start-up, from the records of its checks the hub scored.
pub(super) fn family_costs(scores: &Scores) -> HashMap<&str, FamilyCosts> {
    let mut families = HashMap::new();
    for record in &scores.scoring.checks {
        families
            .entry(record.check.family())
            .or_insert_with(|| FamilyCosts {
                median: record.family_median_cost.billions(BILLIONS_PER_CPU_SECOND),
                startup: record.family_startup.billions(BILLIONS_PER_CPU_SECOND),
            });
    }
    families
}

/// The listed checks a generation requires, the keys it defers, and the estimated cost in
/// billions of each required check, before scaling by measured rounds.
pub(super) struct Selected {
    checks: Vec<TipCheck>,
    deferred: Vec<ResultKey>,
    /// The deferred witnesses and displaced catches of families that run after `master` moves.
    /// The hub asks for every witness it named until the evidence accounts for it.
    witnesses: Vec<CheckName>,
    estimates: HashMap<CheckName, f64>,
}

impl Selected {
    /// Splits the listed `checks` by `keep`, which says in the same order whether each is an
    /// obligation.
    pub(super) fn new(
        checks: Vec<TipCheck>,
        keep: &[bool],
        witnesses: Vec<CheckName>,
        estimates: HashMap<CheckName, f64>,
    ) -> Self {
        let mut selected = Self {
            checks: Vec::new(),
            deferred: Vec::new(),
            witnesses,
            estimates,
        };
        for (check, &keep) in checks.into_iter().zip(keep) {
            if keep {
                selected.checks.push(check);
            } else {
                selected.deferred.push(check.key);
            }
        }
        selected
    }

    /// Prints how many checks the round requires, `why`, and how many it defers.
    pub(super) fn log(&self, evidence: &Evidence, why: &str) {
        eprintln!(
            "ignite: train {} generation {} on {} requires {} checks ({why}) and defers {}",
            evidence.pin.train.0,
            evidence.pin.generation,
            evidence.platform,
            self.checks.len(),
            self.deferred.len()
        );
    }
}

/// Each forced count with its reason, as the selection line prints them.
pub(super) fn by_reason(reasons: &BTreeMap<&str, usize>) -> String {
    let counts: Vec<String> = reasons
        .iter()
        .map(|(reason, n)| format!("{n} {reason}"))
        .collect();
    counts.join(", ")
}

/// Whether the train whose deadline is `deadline` is past it at `now`.
pub(in crate::tip) fn past_deadline(deadline: Option<Timestamp>, now: Timestamp) -> bool {
    deadline.is_some_and(|at| now >= at)
}

impl TipVerifier {
    pub(in crate::tip) fn candidate_checks_for(
        &self,
        ctx: &Context,
        tip: &Commit,
        phase: ListingPhase,
        filter: FamilyFilter<'_>,
    ) -> ignite_core::traits::Result<TipSet> {
        let off = self
            .fleet_notice()
            .map_or_else(BTreeSet::new, |notice| notice.off_platforms);
        self.work
            .candidate_checks(ctx, tip, phase, &self.displaced_catches, &off, filter)
    }

    /// List every family that can still matter at the deadline before launching
    /// work that only contributes to value selection. Sweeps use the full listing.
    pub(super) fn discover_train(
        &self,
        ctx: &Context,
        base: &Commit,
        evidence: &Evidence,
    ) -> ignite_core::traits::Result<TipSet> {
        let tip = &evidence.pin.head;
        let attempt = self.train.as_ref().expect("claimed train");
        let Some(deadline) = attempt
            .deadline
            .filter(|_| ctx.config.train.verify_minutes > 0)
        else {
            return self.candidate_checks(ctx, tip, ListingPhase::All);
        };
        let required = self.deadline_families(ctx, base, evidence);
        let mut listing = self.candidate_checks_for(
            ctx,
            tip,
            ListingPhase::All,
            FamilyFilter::Required(&required),
        )?;
        if ctx.clock.now() < deadline {
            let optional = self.candidate_checks_for(
                ctx,
                tip,
                ListingPhase::Other,
                FamilyFilter::Optional {
                    required: &required,
                    deadline,
                },
            )?;
            if ctx.clock.now() < deadline {
                listing.extend_families(optional);
                return Ok(listing);
            }
        }
        // Discovery can reveal another edited family. A partial optional listing
        // cannot prove it passed. List it without a cutoff, as in a fresh round.
        let mut missing = self.deadline_families(ctx, base, evidence);
        missing.retain(|name| !required.contains(name));
        if !missing.is_empty() {
            listing.extend_families(self.candidate_checks_for(
                ctx,
                tip,
                ListingPhase::Other,
                FamilyFilter::Required(&missing),
            )?);
        }
        Ok(listing)
    }

    /// Build families are included separately by the candidate manifest.
    fn deadline_families(
        &self,
        ctx: &Context,
        base: &Commit,
        evidence: &Evidence,
    ) -> BTreeSet<String> {
        let attempt = self.train.as_ref().expect("claimed train");
        let mut families: BTreeSet<String> = attempt
            .forced_failures(evidence)
            .into_iter()
            .map(|check| check.family().to_owned())
            .collect();
        families.extend(
            evidence
                .passed
                .iter()
                .map(|key| key.check.family().to_owned()),
        );
        families.extend(
            ctx.config
                .rules
                .protected
                .iter()
                .filter_map(|entry| entry.split_once(':').map(|(family, _)| family.to_owned())),
        );
        families.extend(
            self.displaced_catches
                .iter()
                .map(|check| check.family().to_owned()),
        );
        families.extend(self.work.edited_families(ctx, base, &evidence.pin.head));
        families
    }

    /// Returns the generation's obligations and records the other listed keys in
    /// `evidence.deferred`. With `verify_minutes = 0`, or without scores, every listed check is
    /// an obligation.
    pub(in crate::tip) fn select_train(
        &mut self,
        ctx: &Context,
        base: &Commit,
        evidence: &mut Evidence,
        checks: Vec<TipCheck>,
    ) -> Vec<TipCheck> {
        let selected = self.split_train(ctx, base, evidence, checks);
        evidence.deferred = selected.deferred;
        evidence.dropped_witnesses.extend(selected.witnesses);
        evidence.dropped_witnesses.sort();
        evidence.dropped_witnesses.dedup();
        if let Some(attempt) = self.train.as_mut() {
            attempt.estimates = selected.estimates;
        }
        selected.checks
    }

    fn split_train(
        &self,
        ctx: &Context,
        base: &Commit,
        evidence: &Evidence,
        checks: Vec<TipCheck>,
    ) -> Selected {
        let all = |checks| Selected {
            checks,
            deferred: Vec::new(),
            witnesses: Vec::new(),
            estimates: HashMap::new(),
        };
        let minutes = ctx.config.train.verify_minutes;
        let Some(attempt) = self.train.as_ref().filter(|_| minutes > 0) else {
            return all(checks);
        };
        let tip = &evidence.pin.head;
        let Some(edited) = self.work.edited_checks(ctx, base, tip, &checks) else {
            eprintln!(
                "ignite: train {} generation {}: the train's changed paths cannot be read, so \
                 every listed check is required",
                evidence.pin.train.0, evidence.pin.generation
            );
            return all(checks);
        };
        if past_deadline(attempt.deadline, ctx.clock.now()) {
            return self.split_late(ctx, attempt, evidence, &edited, checks);
        }
        let refs: Vec<&TipCheck> = checks.iter().collect();
        let Some(scores) = self.score(ctx, base, tip, &refs) else {
            eprintln!(
                "ignite: train {} generation {}: no check scores, so every listed check is required",
                evidence.pin.train.0, evidence.pin.generation
            );
            return all(checks);
        };
        // The hub's records can take minutes to read, and the deadline can pass meanwhile.
        let now = ctx.clock.now();
        if past_deadline(attempt.deadline, now) {
            return self.split_late(ctx, attempt, evidence, &edited, checks);
        }
        let earlier = self.earlier_rounds(&evidence.pin, evidence.platform);
        let failed = attempt.forced_failures(evidence);
        let verdicts: HashSet<&ResultKey> =
            evidence.passed.iter().chain(&evidence.failed).collect();
        // Any other check that was an obligation earlier in this train stays one, charged to the
        // budget (see `Candidate::kept`).
        let kept: HashSet<&CheckName> = evidence
            .required
            .iter()
            .chain(&evidence.passed)
            .map(|key| &key.check)
            .chain(&attempt.obligations)
            .collect();
        let families = family_costs(&scores);
        let claim = ctx.config.tip.claim_seconds;
        let open = |check: &TipCheck| {
            scores
                .record(&check.check)
                .and_then(|r| r.regression.as_ref())
        };
        let mut reasons: BTreeMap<&str, usize> = BTreeMap::new();
        let mut estimates: HashMap<CheckName, f64> = HashMap::new();
        let candidates: Vec<Candidate<'_>> = checks
            .iter()
            .map(|check| {
                let reason =
                    self.forced_reason(ctx, &scores, &failed, &edited, &attempt.tickets, check);
                if let Some(reason) = reason {
                    *reasons.entry(reason).or_default() += 1;
                }
                let estimate = billions(&scores, check, &families, claim);
                estimates.insert(check.check.clone(), estimate);
                Candidate {
                    check: &check.check,
                    forced: reason.is_some(),
                    kept: kept.contains(&check.check),
                    never_by_value: scores.after_master(check)
                        || open(check).is_some_and(|ticket| !attempt.tickets.contains(ticket)),
                    value: scores.value(check),
                    billions: estimate * earlier.ratio,
                }
            })
            .collect();
        let rate = class_rates(ctx).tip();
        // The kept checks that already have a verdict ran in earlier rounds, and `obligations`
        // charges them. The earlier rounds' wall time beyond that is charged here.
        let ran_before = checks
            .iter()
            .zip(&candidates)
            .filter(|(check, c)| c.kept && !c.forced && verdicts.contains(&check.key))
            .map(|(_, c)| c.billions / rate)
            .sum::<f64>();
        let budget = spent::Budget::new(minutes, attempt.deadline, now, earlier, ran_before);
        let keep = obligations(&candidates, budget.seconds * rate);
        let forced: usize = reasons.values().sum();
        let kept_count = candidates.iter().filter(|c| c.kept && !c.forced).count();
        drop(candidates);
        let witnesses = self.nightly_witnesses(&checks, &keep, |c| scores.after_master(c));
        let selected = Selected::new(checks, &keep, witnesses, estimates);
        selected.log(
            evidence,
            &format!(
                "{forced} forced [{}], {kept_count} kept from earlier rounds, {budget}",
                by_reason(&reasons)
            ),
        );
        selected
    }

    /// The checks not kept that are witnesses or displaced catches of families that run after
    /// `master` moves, as `after_master` says.
    pub(super) fn nightly_witnesses(
        &self,
        checks: &[TipCheck],
        keep: &[bool],
        after_master: impl Fn(&TipCheck) -> bool,
    ) -> Vec<CheckName> {
        let named = |c: &TipCheck| c.witness() || self.displaced_catches.contains(&c.check);
        let deferred = checks.iter().zip(keep).filter(|(_, keep)| !**keep);
        deferred
            .filter(|(check, _)| named(check) && after_master(check))
            .map(|(check, _)| check.check.clone())
            .collect()
    }

    /// Why `check` is required whatever the budget before the deadline, the first reason that
    /// applies, or `None`.
    fn forced_reason(
        &self,
        ctx: &Context,
        scores: &Scores,
        failed: &HashSet<&CheckName>,
        edited: &HashSet<CheckName>,
        tickets: &HashSet<TicketId>,
        check: &TipCheck,
    ) -> Option<&'static str> {
        let record = scores.record(&check.check);
        let after_master = scores.after_master(check);
        if failed.contains(&check.check) {
            Some("failed")
        } else if check.is_build() {
            Some("builds")
        } else if check.witness() && !after_master {
            Some("witnesses")
        } else if ctx.config.rules.protects_by_name(check.check.as_str()) {
            Some("protected")
        } else if self.displaced_catches.contains(&check.check) && !after_master {
            Some("displaced catches")
        } else if edited.contains(&check.check) {
            Some("edited")
        } else if record
            .and_then(|r| r.regression.as_ref())
            .is_some_and(|ticket| tickets.contains(ticket))
        {
            Some("repaired here")
        } else {
            None
        }
    }
}

impl TipVerifier {
    /// Orders `queue` so the checks most likely to catch a product defect per second run first:
    /// families by their rate, and each family's batches by theirs. A batch's rate is the sum of
    /// its checks' `value * billions` (the chance that they catch a defect in the train's
    /// commits) over the sum of their billions. The sorts are stable, so equal rates keep the
    /// order the batches were cut in, and a batch keeps the checks it was cut with, so a
    /// family's variants that its batching keeps together stay together. Without scores the
    /// queue keeps its order.
    pub(in crate::tip) fn rank_train_queue(
        &self,
        ctx: &Context,
        to_run: &[&TipCheck],
        tip: &Commit,
        queue: &mut [FamilyBatches],
    ) {
        let Some(base) = self.train.as_ref().map(super::Attempt::base) else {
            return;
        };
        let Some(scores) = self.score(ctx, base, tip, to_run) else {
            return;
        };
        let families = family_costs(&scores);
        let claim = ctx.config.tip.claim_seconds;
        let weight: HashMap<&CheckName, (f64, f64)> = to_run
            .iter()
            .map(|check| {
                let cost = billions(&scores, check, &families, claim);
                (&check.check, (scores.value(check) * cost, cost))
            })
            .collect();
        let rate = |names: &[CheckName]| {
            let (caught, cost) = names
                .iter()
                .filter_map(|name| weight.get(name))
                .fold((0., 0.), |(p, c), (wp, wc)| (p + wp, c + wc));
            if cost > 0. { caught / cost } else { 0. }
        };
        for (_, batches) in queue.iter_mut() {
            batches.sort_by(|a, b| rate(&b.1).total_cmp(&rate(&a.1)));
        }
        let family_rate = |batches: &[(u32, Vec<CheckName>)]| {
            let all: Vec<CheckName> = batches.iter().flat_map(|(_, n)| n.clone()).collect();
            rate(&all)
        };
        queue.sort_by(|a, b| family_rate(&b.1).total_cmp(&family_rate(&a.1)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> CheckName {
        CheckName::new(text).unwrap()
    }

    #[test]
    fn takes_forced_checks_then_the_best_valued_until_the_next_one_would_pass_the_budget() {
        let names = [
            name("unit:a"),
            name("unit:b"),
            name("unit:c"),
            name("unit:d"),
        ];
        let candidate = |i: usize, forced, value, billions| Candidate {
            check: &names[i],
            forced,
            kept: false,
            never_by_value: false,
            value,
            billions,
        };
        let candidates = [
            candidate(0, false, 1.0, 50.0),
            candidate(1, true, 0.0, 500.0),
            candidate(2, false, 2.0, 60.0),
            candidate(3, false, 3.0, 10.0),
        ];
        // `d` (value 3) and `c` (value 2) fit in 80; `a` would pass it, so it stops there.
        assert_eq!(obligations(&candidates, 80.0), [false, true, true, true]);
        assert_eq!(obligations(&candidates, 0.0), [false, true, false, false]);
        let ties = [
            candidate(2, false, 1.0, 10.0),
            candidate(0, false, 1.0, 10.0),
        ];
        assert_eq!(obligations(&ties, 10.0), [false, true]);
        let never_by_value = [Candidate {
            never_by_value: true,
            ..candidate(3, false, 9.0, 1.0)
        }];
        assert_eq!(obligations(&never_by_value, 80.0), [false]);
        // `c`, kept from an earlier round, spends 60 of the 80 first, so `d` (10) still fits and
        // `a` (50) does not.
        let kept = [
            Candidate {
                kept: true,
                ..candidate(2, false, 0.0, 60.0)
            },
            candidate(0, false, 1.0, 50.0),
            candidate(3, false, 3.0, 10.0),
        ];
        assert_eq!(obligations(&kept, 80.0), [true, false, true]);
    }

    #[test]
    fn a_check_pays_the_start_up_in_proportion_to_the_part_of_a_batch_it_fills() {
        let rate = BILLIONS_PER_CPU_SECOND;
        let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} != {b}");
        // A 60-second claim less a 10-second start-up holds 50 seconds of checks: a 5-second
        // check fills a tenth of the batch and pays a tenth of the start-up.
        close(with_startup(5.0 * rate, 10.0 * rate, 60.0), 6.0 * rate);
        // A start-up over half the claim still leaves half the claim for checks.
        close(with_startup(3.0 * rate, 45.0 * rate, 60.0), 7.5 * rate);
        // A check that fills a batch alone pays the whole start-up, and no start-up costs nothing.
        close(with_startup(90.0 * rate, 10.0 * rate, 60.0), 100.0 * rate);
        close(with_startup(5.0 * rate, 0.0, 60.0), 5.0 * rate);
    }
}
