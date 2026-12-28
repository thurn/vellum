//! The lines of `ignite test`, `ignite check` and `ignite land` that say where time went apart
//! from running checks: a `built` line per product built, the `listed` line for the families
//! whose `list` command ran, the `took` line that splits the command's time into its stages,
//! and the `slow` line that names every other step of five seconds or more.
//!
//! A step that is neither a build, a listing nor a check run, such as hashing a large family's
//! inputs or waiting for a build another command started, was once reported nowhere: on
//! 2026-11-19 `ignite test` of a one-line card change took 300 s, and its lines accounted for
//! 130 s of them.

mod left_over;

use std::collections::BTreeMap;

use ignite_core::ids::{Commit, RecordId, TreeId};
use ignite_core::protocol::hub::{CompileUnit, Record};
use ignite_core::protocol::{Class, Outcome, Usage};
use ignite_core::time::Timestamp;
use ignite_core::traits::RunResult;
use serde_json::json;

use super::{Built, CheckRun, Checks, ListingTime, OpenTree, RunOptions, plan};
use crate::server::Context;

/// The shortest step that [`CheckRun::slow`] keeps, in seconds.
const KEPT_S: f64 = 1.0;

/// The shortest step the `slow` line names, in seconds.
const SHOWN_S: f64 = 5.0;

/// The commit `head`'s branch is based on: its merge base with the integration branch as this
/// checkout last fetched it, which `ignite start` and `ignite sync` both move the tree onto.
/// Two builds of one tree with the same base differ only by the agent's own commits and edits;
/// with different bases, the tree was moved onto a newer integration branch between them. A
/// head commit alone cannot say which: a later rebase rewrites the commits, so git ancestry
/// between two builds' heads is lost. `None` when git cannot answer, so the record still goes.
fn base_of(ctx: &Context, tree: &OpenTree, head: &Commit) -> Option<Commit> {
    let tip = ctx.git.known_tip(&ctx.config.repository.staging).ok()?;
    ctx.git.merge_base(&tree.path, head, &tip).ok()
}

/// Whether the work was asked to stop or its caller left, so a command that ended says nothing.
pub(super) fn ended_early() -> bool {
    crate::steps::current().is_some_and(|activity| activity.cancelled())
        || crate::steps::leave::left()
}

/// When a step started, read from the context's clock.
#[derive(Clone, Copy)]
pub(crate) struct Stopwatch(Timestamp);

impl Stopwatch {
    pub(crate) fn start(ctx: &Context) -> Self {
        Self(ctx.clock.now())
    }

    pub(super) fn at(started: Timestamp) -> Self {
        Self(started)
    }

    /// Seconds since the step started.
    pub(crate) fn seconds(self, ctx: &Context) -> f64 {
        ctx.clock.now().seconds_since(self.0).max(0.0)
    }

    pub(super) fn ended(self, name: &'static str, at: Timestamp) -> Stage {
        Stage {
            name,
            seconds: at.seconds_since(self.0).max(0.0),
            from: self.0,
            at,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stage {
    name: &'static str,
    pub(super) seconds: f64,
    from: Timestamp,
    at: Timestamp,
}

impl Checks {
    /// Sends a record of one command to the hub, or queues it when the hub cannot take it.
    /// Returns the ID the hub gave the record, if it took it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn record(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        family: &str,
        options: &RunOptions,
        usage: &Usage,
        verb: &str,
        ran_checks: bool,
        build: Option<(&str, Option<&str>)>,
        outcome: Option<Outcome>,
        compile_units: Vec<CompileUnit>,
    ) -> Option<RecordId> {
        let ticket = options.ticket.clone().or_else(crate::steps::ticket);
        let operation_id = self
            .cache
            .operation_id(ticket.as_ref(), options.session.as_ref());
        // A listing may be repeated on every poll. Only a check
        // command or a real build is progress on the candidate. A skipped build carries the
        // commit too, so the build report can count it among a landing's builds.
        let commit = if matches!(verb, "build" | "build-skipped" | "test")
            || (verb == "tip" && ran_checks)
        {
            crate::trees::head::commit_at(&tree.path).or_else(|| self.trees.head(&tree.path).ok())
        } else {
            None
        };
        let base = commit.as_ref().and_then(|head| base_of(ctx, tree, head));
        #[allow(clippy::cast_precision_loss)]
        let record = Record {
            machine: ctx.machine.clone(),
            ticket,
            session: options.session.clone(),
            tree: Some(tree.id.clone()),
            verb: verb.to_owned(),
            class: options.class,
            family: Some(family.to_owned()),
            queued_s: usage.queued_s,
            wall_s: usage.wall_s,
            cpu_s: usage.cpu_s,
            instructions: usage.instructions.map(|n| n as f64),
            peak_mb: usage.peak_mb,
            outcome,
            commit,
            base,
            ignite: self.settings.ignite.clone(),
            at: ctx.clock.now(),
            bytes_freed: None,
            operation_id,
            build_reason: build.map(|(reason, _)| reason.to_owned()),
            build_for: build.and_then(|(_, family)| family.map(str::to_owned)),
            disk: None,
            waiting_for: None,
            refusal: None,
            compile_units,
        };
        self.cache.record(&record)
    }

    /// Whether a check command of `class` that did not succeed is recorded as failed. Only tip
    /// rounds and landings say so. One that hung or that a signal ended gave no verdict, and
    /// neither did a landing's command that ended because the landing was stopped or the disk was
    /// full.
    pub(super) fn command_failed(&self, class: Class, result: &RunResult) -> bool {
        if result.hung || result.exit.is_none_or(|code| code == 0) {
            return false;
        }
        match class {
            Class::Tip => true,
            Class::Land => !ended_early() && !self.ended_by_full_disk(result),
            Class::Agent | Class::Idle | Class::Batch => false,
        }
    }

    /// Records the gate's wall time separately from its stages and their child commands.
    /// A check's ticket comes from the activity because the gate options reserve their ticket
    /// for landing-only check selection.
    pub(super) fn record_gate(
        &self,
        tree: &TreeId,
        options: &RunOptions,
        gate: &Stage,
        run: &CheckRun,
    ) {
        let outcome = if run.passed() {
            Outcome::Pass
        } else if run.count(Outcome::Fail) > 0 {
            Outcome::Fail
        } else {
            Outcome::Incomplete
        };
        if options.verb == "check" {
            let failed: Vec<_> = run
                .outcomes
                .iter()
                .filter(|(_, verdict)| *verdict == Outcome::Fail)
                .map(|(check, _)| check.clone())
                .collect();
            let ticket = options.ticket.clone().or_else(crate::steps::ticket);
            self.cache
                .operation(ticket.as_ref(), options.session.as_ref(), &failed, &[]);
        }
        self.record_gate_spans(tree, options, Some((gate, outcome)), &run.stages);
    }

    /// Records checks that a landing runs outside its gate: a `baseline` comparison, or the
    /// `replay` of its change on a newer tip.
    pub(crate) fn record_apart(
        &self,
        ctx: &Context,
        tree: &TreeId,
        options: &RunOptions,
        phase: &'static str,
        started: Stopwatch,
    ) {
        let stage = started.ended(phase, ctx.clock.now());
        self.record_gate_spans(tree, options, None, &[stage]);
    }

    fn record_gate_spans(
        &self,
        tree: &TreeId,
        options: &RunOptions,
        gate: Option<(&Stage, Outcome)>,
        stages: &[Stage],
    ) {
        // A landing's replay runs its checks under a verb of its own, but its time is the
        // landing's.
        let verb = match options.verb.as_str() {
            "land" | "replay" => "land",
            "check" => "check",
            _ => return,
        };
        let ticket = options
            .ticket
            .clone()
            .or_else(|| crate::steps::current()?.work().ticket);
        let Some(ticket) = ticket else { return };
        let operation_id = self
            .cache
            .operation_id(Some(&ticket), options.session.as_ref());
        let overall = gate.map(|(stage, outcome)| (stage, Some(outcome)));
        let phases = stages
            .iter()
            .filter(|stage| stage.seconds >= KEPT_S)
            .map(|stage| (stage, None));
        let rows = overall
            .into_iter()
            .chain(phases)
            .map(|(stage, outcome)| {
                json!({
                    "ticket": ticket,
                    "session": options.session,
                    "tree": tree,
                    "operation_id": operation_id,
                    "verb": verb,
                    "phase": stage.name,
                    "outcome": outcome,
                    "wall_s": stage.seconds,
                    "at": stage.at,
                    "ignite": self.settings.ignite,
                })
            })
            .collect();
        // These spans contain commands. Posting them as command records would count their
        // wall time again and mistake time spent waiting for cores for machine speed.
        self.cache.queue_metrics("gate-timing", rows);
    }
}

impl CheckRun {
    /// Records one of the command's stages, which run one after another, as having taken the
    /// seconds since `started`.
    pub(crate) fn stage(&mut self, ctx: &Context, what: &'static str, started: Stopwatch) {
        self.stages.push(started.ended(what, ctx.clock.now()));
    }

    /// Records a step inside a stage as having taken the seconds since `started`, if it took at
    /// least a second; the `slow` line names the steps of [`SHOWN_S`] or more.
    pub(crate) fn slow(&mut self, ctx: &Context, what: impl Into<String>, started: Stopwatch) {
        self.slow_for(what, started.seconds(ctx));
    }

    /// [`CheckRun::slow`] for a step whose seconds were measured apart.
    pub(crate) fn slow_for(&mut self, what: impl Into<String>, seconds: f64) {
        if seconds >= KEPT_S {
            self.slow_steps.push((what.into(), seconds));
        }
    }

    /// Adds `other`, what one family's work found on a thread of its own, after what this run
    /// holds. A build failure already recorded is not recorded again.
    pub(crate) fn absorb(&mut self, other: CheckRun) {
        // Taken apart field by field, so a field added to `CheckRun` cannot be forgotten here.
        let CheckRun {
            outcomes,
            input_hashes,
            advisories,
            failed_keys,
            passed_keys,
            verified_inputs,
            from_cache,
            ran,
            failures,
            builds,
            build_spans,
            build_failures,
            listing_build_failures,
            repeated_listings,
            incomplete_families,
            out_of_scope,
            touched_families,
            skipped,
            ended_outside,
            unlisted,
            cold_families,
            left_whole,
            unselectable,
            unmeasured,
            unaffected,
            wall_s,
            listings,
            listings_kept,
            authoritative_listings,
            declared_families,
            records,
            stages,
            wait_time: _,
            slow_steps,
            spent,
        } = other;
        self.outcomes.extend(outcomes);
        self.input_hashes.extend(input_hashes);
        self.advisories.extend(advisories);
        self.failed_keys.extend(failed_keys);
        self.passed_keys.extend(passed_keys);
        self.verified_inputs.extend(verified_inputs);
        self.from_cache += from_cache;
        self.ran += ran;
        self.failures.extend(failures);
        self.builds.extend(builds);
        self.build_spans.extend(build_spans);
        for (product, output) in build_failures {
            if !self.build_failures.iter().any(|(p, _)| *p == product) {
                self.build_failures.push((product, output));
            }
        }
        self.listing_build_failures.extend(listing_build_failures);
        self.repeated_listings.extend(repeated_listings);
        self.incomplete_families.extend(incomplete_families);
        self.out_of_scope.extend(out_of_scope);
        self.touched_families.extend(touched_families);
        self.skipped += skipped;
        self.ended_outside |= ended_outside;
        self.unlisted.extend(unlisted);
        self.cold_families.extend(cold_families);
        self.left_whole.extend(left_whole);
        self.unselectable.extend(unselectable);
        self.unmeasured.extend(unmeasured);
        self.unaffected.extend(unaffected);
        self.wall_s += wall_s;
        self.listings.extend(listings);
        self.listings_kept += listings_kept;
        for (family, listed) in authoritative_listings {
            self.authoritative_listings
                .entry(family)
                .or_default()
                .extend(listed);
        }
        self.declared_families.extend(declared_families);
        self.records.extend(records);
        self.stages.extend(stages);
        self.slow_steps.extend(slow_steps);
        for (family, other) in spent {
            let mine = self.spent.entry(family).or_default();
            mine.seconds += other.seconds;
            mine.billions += other.billions;
        }
    }

    /// Adds what one of `family`'s check commands spent: to the seconds the check commands ran,
    /// and to the family's own spending, which its budget is compared with.
    pub(super) fn spend(&mut self, family: &str, usage: &Usage) {
        self.wall_s += usage.wall_s;
        self.spent.entry(family.to_owned()).or_default().add(usage);
    }
}

/// The `took` line splits elapsed time into stage work, waiting and other work.
/// Only time when no active family could make progress is charged to waiting.
pub(crate) fn took_line(run: &CheckRun, total: f64) -> Option<(String, String)> {
    if total < SHOWN_S {
        return None;
    }
    let total = Timestamp::EPOCH.plus_seconds(total).millis();
    let spans = &run.wait_time.spans;
    let waiting: i64 = spans
        .iter()
        .map(|(from, to)| to.millis() - from.millis())
        .sum();
    let mut parts = Vec::new();
    let mut waiting_at = None;
    for stage in run.stages.iter().filter(|stage| stage.seconds >= KEPT_S) {
        let blocked: i64 = spans
            .iter()
            .map(|(from, to)| (to.min(&stage.at).millis() - from.max(&stage.from).millis()).max(0))
            .sum();
        let stage_ms = stage.at.millis() - stage.from.millis();
        parts.push((stage.name, (stage_ms - blocked).max(0)));
        if blocked > 0 {
            waiting_at.get_or_insert(parts.len());
        }
    }
    if waiting > 0 {
        parts.insert(waiting_at.unwrap_or(parts.len()), ("waiting", waiting));
    }
    let other = total - parts.iter().map(|(_, millis)| millis).sum::<i64>();
    // Carry fractional seconds forward so the displayed parts add to the displayed total.
    parts.push(("other", other.max(0)));
    let seconds = |millis| (millis + 500) / 1000;
    let mut elapsed = 0;
    let named: Vec<_> = parts
        .into_iter()
        .filter_map(|(name, millis)| {
            let before = seconds(elapsed);
            elapsed += millis;
            let rounded = seconds(elapsed) - before;
            match name {
                "other" | "waiting" if rounded == 0 => None,
                "waiting" => run
                    .wait_time
                    .longest
                    .as_ref()
                    .map(|reason| format!("waiting {rounded} s ({reason})")),
                _ => Some(format!("{name} {rounded} s")),
            }
        })
        .collect();
    let total = seconds(total);
    let text = if named.is_empty() {
        format!("{total} s")
    } else {
        format!("{total} s: {}", named.join(", "))
    };
    Some(("took".to_owned(), text))
}

/// The `slow` line: every step of [`SHOWN_S`] seconds or more that no `built` or `listed` line
/// names, longest first, or `None` when there is none. Steps on threads of their own may
/// overlap, so their seconds can add up to more than the command took. A step that several
/// families took, such as waiting for the one build they all need, is named once, with its
/// longest time and how many times it was taken.
///
/// `slow     waiting for the build of b3d 92 s, 3 times; keying b3d-every-tick 25 s`
pub(crate) fn slow_line(run: &CheckRun) -> Option<(String, String)> {
    let mut steps: BTreeMap<&str, (f64, usize)> = BTreeMap::new();
    let left_over = left_over::step(run);
    let named = run.slow_steps.iter().chain(&left_over);
    for (what, seconds) in named.filter(|(_, s)| *s >= SHOWN_S) {
        let step = steps.entry(what.as_str()).or_insert((0.0, 0));
        step.0 = step.0.max(*seconds);
        step.1 += 1;
    }
    if steps.is_empty() {
        return None;
    }
    let mut slow: Vec<(&str, (f64, usize))> = steps.into_iter().collect();
    slow.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
    let named: Vec<String> = slow
        .iter()
        .map(|(what, (seconds, times))| match times {
            1 => format!("{what} {seconds:.0} s"),
            _ => format!("{what} {seconds:.0} s, {times} times"),
        })
        .collect();
    Some(("slow".to_owned(), named.join("; ")))
}

/// How many families the `listed` line names.
const SLOWEST: usize = 3;

/// How many crates a `built` line names as the costliest it compiled.
pub(crate) const COSTLIEST: usize = 3;

pub(crate) fn built_lines(run: &CheckRun) -> Vec<(String, String)> {
    run.builds
        .iter()
        .map(|b| ("built".to_owned(), built_line(b)))
        .collect()
}

/// `ignite-tests in 319 s, 191 CPU-s, 0.6 cores busy (22 crates recompiled; most CPU:
/// ignite_daemon 80 s, ignite_core 31 s, rusqlite 12 s)`: the wall time, the CPU seconds and
/// the cores they kept busy on average, the seconds spent queued for cores when there were any,
/// how many crates were compiled and the [`COSTLIEST`] of them by CPU seconds.
fn built_line(b: &Built) -> String {
    let running = (b.wall_s - b.queued_s).max(b.wall_s.min(1.0)).max(0.001);
    let queued = if b.queued_s >= 1.0 {
        format!(" ({:.0} s queued)", b.queued_s)
    } else {
        String::new()
    };
    let crates = match b.rebuilt {
        Some(1) => "1 crate recompiled".to_owned(),
        Some(n) => format!("{n} crates recompiled"),
        None => "crates recompiled unknown".to_owned(),
    };
    let named: Vec<String> = b
        .costliest
        .iter()
        .map(|(name, cpu_s)| format!("{name} {cpu_s:.0} s"))
        .collect();
    let crates = if named.is_empty() {
        crates
    } else {
        format!("{crates}; most CPU: {}", named.join(", "))
    };
    format!(
        "{} in {:.0} s{queued}, {:.0} CPU-s, {:.1} cores busy ({crates})",
        b.product,
        b.wall_s,
        b.cpu_s,
        b.cpu_s / running,
    )
}

/// The `listed` line: the seconds spent running `list` commands, how many families were listed
/// afresh and how many came from kept listings, and the slowest families, each with what its
/// listing waited for: Cargo's lock, or compiling. `None` when no family was listed either way.
///
/// `listed   1,003 s listing 4 families afresh, 12 kept; slowest: rust 640 s (600 s waiting
/// for Cargo's lock; 31 crates compiled in 38 s), iroh 300 s (212 crates compiled in 290 s),
/// ignite 19 s`
pub(crate) fn listed_line(run: &CheckRun) -> Option<(String, String)> {
    let kept = run.listings_kept;
    if run.listings.is_empty() && kept == 0 {
        return None;
    }
    let mut by_family: BTreeMap<&str, ListingTime> = BTreeMap::new();
    for listing in &run.listings {
        let total = by_family
            .entry(listing.family.as_str())
            .or_insert_with(|| ListingTime {
                family: listing.family.clone(),
                ..ListingTime::default()
            });
        total.wall_s += listing.wall_s;
        total.cpu_s += listing.cpu_s;
        total.compiled += listing.compiled;
        total.compile_s += listing.compile_s;
        total.lock_s += listing.lock_s;
    }
    let fresh = by_family.len();
    if fresh == 0 {
        return Some((
            "listed".to_owned(),
            format!("nothing listed afresh, {kept} kept"),
        ));
    }
    let seconds: f64 = by_family.values().map(|t| t.wall_s).sum();
    let mut slowest: Vec<&ListingTime> = by_family.values().collect();
    slowest.sort_by(|a, b| b.wall_s.total_cmp(&a.wall_s));
    let named: Vec<String> = slowest
        .iter()
        .take(SLOWEST)
        .map(|t| family_text(t))
        .collect();
    let word = if fresh == 1 { "family" } else { "families" };
    Some((
        "listed".to_owned(),
        format!(
            "{} s listing {fresh} {word} afresh, {kept} kept; slowest: {}",
            plan::thousands(seconds.round() as usize),
            named.join(", ")
        ),
    ))
}

/// `rust 640 s (600 s waiting for Cargo's lock; 31 crates compiled in 38 s)`: one family's
/// listing seconds, and what of them went to Cargo's lock and to compiling when either did.
fn family_text(time: &ListingTime) -> String {
    let mut parts = Vec::new();
    if time.lock_s >= 1.0 {
        parts.push(format!("{:.0} s waiting for Cargo's lock", time.lock_s));
    }
    if time.compiled > 0 {
        let word = if time.compiled == 1 {
            "crate"
        } else {
            "crates"
        };
        parts.push(format!(
            "{} {word} compiled in {:.0} s",
            time.compiled, time.compile_s
        ));
    }
    let why = if parts.is_empty() {
        String::new()
    } else {
        format!(" ({})", parts.join("; "))
    };
    format!("{} {:.0} s{why}", time.family, time.wall_s)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Barrier};

    use ignite_core::fakes::FakeClock;
    use ignite_core::traits::Clock;

    use super::*;
    use crate::steps::{self, Kind, Steps, Work};

    fn built(rebuilt: Option<usize>) -> Built {
        Built {
            product: "ignite-tests".to_owned(),
            wall_s: 319.0,
            rebuilt,
            costliest: Vec::new(),
            cpu_s: 191.0,
            queued_s: 19.0,
        }
    }

    #[test]
    fn the_line_shows_crates_cpu_seconds_cores_and_queueing() {
        assert_eq!(
            built_line(&built(Some(22))),
            "ignite-tests in 319 s (19 s queued), 191 CPU-s, 0.6 cores busy (22 crates recompiled)"
        );
        assert!(built_line(&built(Some(1))).ends_with("(1 crate recompiled)"));
    }

    #[test]
    fn the_line_names_the_costliest_crates() {
        let mut b = built(Some(85));
        b.costliest = vec![("bevy_render".to_owned(), 41.4), ("cards".to_owned(), 9.6)];
        assert!(
            built_line(&b)
                .ends_with("(85 crates recompiled; most CPU: bevy_render 41 s, cards 10 s)"),
            "{}",
            built_line(&b)
        );
    }

    #[test]
    fn a_build_with_no_recorded_compiles_says_the_count_is_unknown() {
        assert!(built_line(&built(None)).ends_with("(crates recompiled unknown)"));
    }

    fn listing(
        family: &str,
        wall_s: f64,
        compiled: usize,
        compile_s: f64,
        lock_s: f64,
    ) -> ListingTime {
        ListingTime {
            family: family.to_owned(),
            cpu_s: 0.,
            wall_s,
            compiled,
            compile_s,
            lock_s,
            ..ListingTime::default()
        }
    }

    #[test]
    fn the_listed_line_names_the_slowest_families_and_what_they_waited_for() {
        let run = CheckRun {
            listings: vec![
                listing("ignite", 19.0, 0, 0.0, 0.0),
                listing("rust", 640.0, 31, 38.0, 600.0),
                listing("script", 9.0, 0, 0.0, 0.0),
                listing("iroh", 300.0, 212, 290.0, 0.0),
            ],
            listings_kept: 12,
            ..CheckRun::default()
        };
        let (label, text) = listed_line(&run).unwrap();
        assert_eq!(label, "listed");
        assert_eq!(
            text,
            "968 s listing 4 families afresh, 12 kept; slowest: rust 640 s (600 s waiting for \
             Cargo's lock; 31 crates compiled in 38 s), iroh 300 s (212 crates compiled in 290 \
             s), ignite 19 s"
        );
    }

    #[test]
    fn a_family_listed_twice_counts_once_with_both_listings() {
        let run = CheckRun {
            listings: vec![
                listing("rust", 10.0, 1, 5.0, 0.0),
                listing("rust", 20.0, 2, 8.0, 0.0),
            ],
            ..CheckRun::default()
        };
        let (_, text) = listed_line(&run).unwrap();
        assert_eq!(
            text,
            "30 s listing 1 family afresh, 0 kept; slowest: rust 30 s (3 crates compiled in 13 s)"
        );
    }

    #[test]
    fn the_took_line_splits_the_time_into_stages_and_names_the_rest_other() {
        let run = CheckRun {
            stages: [
                ("opening the tree", 0.4),
                ("finding families", 14.2),
                ("listing", 130.0),
                ("running", 150.0),
            ]
            .into_iter()
            .map(|(name, seconds)| {
                Stopwatch(Timestamp::EPOCH).ended(name, Timestamp::EPOCH.plus_seconds(seconds))
            })
            .collect(),
            ..CheckRun::default()
        };
        assert_eq!(
            took_line(&run, 301.0),
            Some((
                "took".to_owned(),
                "301 s: finding families 14 s, listing 130 s, running 150 s, other 7 s".to_owned()
            ))
        );
        assert_eq!(took_line(&run, 4.0), None);
    }

    fn listing_with_waits(list: impl FnOnce(&FakeClock)) -> String {
        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let steps = Steps::new(clock.clone());
        let activity = steps.begin(Kind::Verb("test".into()), Work::default());
        let _entered = activity.enter();
        let started = Stopwatch(clock.now());
        let measurement = steps::timing::measure();
        list(&clock);
        let stage = started.ended("listing", clock.now());
        let run = CheckRun {
            wait_time: measurement.finish(),
            stages: vec![stage.clone()],
            ..CheckRun::default()
        };
        took_line(&run, stage.seconds).unwrap().1
    }

    #[test]
    fn the_took_line_separates_a_wait_from_listing() {
        let line = listing_with_waits(|clock| {
            clock.advance(1.0);
            let _waiting = steps::waiting("published products in use in tree-07");
            clock.advance(495.0);
        });
        assert_eq!(
            line,
            "496 s: listing 1 s, waiting 495 s (published products in use in tree-07)"
        );
    }

    #[test]
    fn parallel_waits_count_once_and_only_while_every_family_is_blocked() {
        let line = listing_with_waits(|clock| {
            let first_waiting = Barrier::new(2);
            let both_waiting = Barrier::new(2);
            let second_may_work = Barrier::new(2);
            let second_working = Barrier::new(2);
            let done = Barrier::new(2);
            crate::checks::prepare::on_threads(vec![true, false], |first, _| {
                if first {
                    clock.advance(1.0);
                    let _waiting = steps::waiting("published products in use in tree-07");
                    first_waiting.wait();
                    both_waiting.wait();
                    clock.advance(485.0);
                    second_may_work.wait();
                    second_working.wait();
                    clock.advance(5.0);
                } else {
                    first_waiting.wait();
                    clock.advance(5.0);
                    let waiting = steps::waiting_for_cores("two cores for checks");
                    both_waiting.wait();
                    second_may_work.wait();
                    drop(waiting);
                    second_working.wait();
                }
                done.wait();
            });
        });
        assert_eq!(
            line,
            "496 s: listing 11 s, waiting 485 s (published products in use in tree-07)"
        );
    }

    #[test]
    fn the_slow_line_names_each_step_of_five_seconds_or_more_once_longest_first() {
        let mut run = CheckRun {
            slow_steps: vec![
                ("keying b3d-every-tick".to_owned(), 25.0),
                ("reading kept listings".to_owned(), 2.0),
                ("waiting for the build of b3d".to_owned(), 92.0),
                ("waiting for the build of b3d".to_owned(), 90.0),
            ],
            ..CheckRun::default()
        };
        assert_eq!(
            slow_line(&run).unwrap().1,
            "waiting for the build of b3d 92 s, 2 times; keying b3d-every-tick 25 s"
        );
        run.slow_steps.clear();
        assert_eq!(slow_line(&run), None);
    }

    #[test]
    fn absorbing_a_run_adds_its_findings_and_reports_a_failed_build_once() {
        let output = std::path::PathBuf::from("out");
        let mut run = CheckRun {
            from_cache: 1,
            build_failures: vec![("b3d".to_owned(), output.clone())],
            ..CheckRun::default()
        };
        run.absorb(CheckRun {
            from_cache: 2,
            build_failures: vec![("b3d".to_owned(), output)],
            listings: vec![listing("rust", 3.0, 0, 0.0, 0.0)],
            slow_steps: vec![("keying rust".to_owned(), 6.0)],
            ..CheckRun::default()
        });
        assert_eq!(run.from_cache, 3);
        assert_eq!(run.build_failures.len(), 1);
        assert_eq!(run.listings.len(), 1);
        assert_eq!(run.slow_steps.len(), 1);
    }

    #[test]
    fn only_kept_listings_say_so_and_no_listing_prints_nothing() {
        let run = CheckRun {
            listings_kept: 5,
            ..CheckRun::default()
        };
        assert_eq!(
            listed_line(&run).unwrap().1,
            "nothing listed afresh, 5 kept"
        );
        assert_eq!(listed_line(&CheckRun::default()), None);
    }
}
