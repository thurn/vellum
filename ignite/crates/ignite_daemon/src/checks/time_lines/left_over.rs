//! The listing time that neither a `list` command nor a build accounts for.
//!
//! The `listed` and `built` lines name what ran. A listing stage also waits for cores, shared
//! resources and other commands' locks, and keys what it listed. In the 24 hours to 8:35 AM
//! Pacific on 2026-12-23 one machine's landing gates spent about 7,000 s that way, and no line
//! gave the total, so the loss was found only by adding up a day of replies.

use ignite_core::protocol::Usage;

use super::{Context, Stage};
use crate::checks::{CheckRun, units};

/// The `took` line's name for the stage that lists families.
const LISTING: &str = "listing";

impl CheckRun {
    /// Records that a build with this `usage` has just ended. Its wait for cores comes before
    /// the seconds it ran, so it is not part of the span.
    pub(in crate::checks) fn build_ran(&mut self, ctx: &Context, usage: &Usage) {
        let ended = ctx.clock.now().millis();
        let ran = units::seconds_to_ms(usage.wall_s.max(0.0));
        self.build_spans.push((ended - ran, ended));
    }
}

/// The seconds of the run's listing stages during which no `list` command and no build of this
/// run was running, as a step of the `slow` line. The steps that line names beside it say what
/// the time went to, so a total well above theirs is a loss nothing measures yet.
pub(super) fn step(run: &CheckRun) -> Option<(String, f64)> {
    let mut ran: Vec<(i64, i64)> = run
        .listings
        .iter()
        .flat_map(|listing| listing.spans.iter().copied())
        .chain(run.build_spans.iter().copied())
        .collect();
    ran.sort_unstable();
    let idle: i64 = run
        .stages
        .iter()
        .filter(|stage| stage.name == LISTING)
        .map(|stage| idle_ms(stage, &ran))
        .sum();
    #[allow(clippy::cast_precision_loss)]
    let seconds = idle as f64 / 1000.0;
    (idle > 0).then(|| ("listing with no list or build running".to_owned(), seconds))
}

/// The milliseconds of `stage` that no span of `ran`, sorted by start, covers.
fn idle_ms(stage: &Stage, ran: &[(i64, i64)]) -> i64 {
    let end = stage.at.millis();
    let mut covered_to = stage.from.millis();
    let mut idle = 0;
    for &(from, to) in ran {
        idle += (from.min(end) - covered_to).max(0);
        covered_to = covered_to.max(to.min(end));
    }
    idle + (end - covered_to).max(0)
}

#[cfg(test)]
mod tests {
    use ignite_core::time::Timestamp;

    use super::super::{ListingTime, Stopwatch, slow_line};
    use super::*;

    fn stage(name: &'static str, from: f64, to: f64) -> Stage {
        let at = |s| Timestamp::EPOCH.plus_seconds(s);
        Stopwatch(at(from)).ended(name, at(to))
    }

    fn listed(family: &str, from_ms: i64, to_ms: i64) -> ListingTime {
        ListingTime {
            family: family.to_owned(),
            spans: vec![(from_ms, to_ms)],
            ..ListingTime::default()
        }
    }

    #[test]
    fn the_slow_line_names_listing_time_that_no_list_or_build_covers() {
        let run = CheckRun {
            stages: vec![
                stage("listing", 0.0, 10.0),
                stage("running", 10.0, 100.0),
                stage("listing", 100.0, 200.0),
            ],
            // The lists overlap each other, and one starts before its stage.
            listings: vec![
                listed("a", 0, 10_000),
                listed("b", 95_000, 120_000),
                listed("c", 110_000, 130_000),
            ],
            build_spans: vec![(150_000, 180_000)],
            slow_steps: vec![("keying a".to_owned(), 15.0)],
            ..CheckRun::default()
        };

        assert_eq!(
            slow_line(&run).unwrap().1,
            "listing with no list or build running 40 s; keying a 15 s"
        );
    }

    #[test]
    fn listing_time_that_lists_and_builds_cover_is_not_named() {
        let run = CheckRun {
            stages: vec![stage("listing", 0.0, 30.0)],
            listings: vec![listed("a", 0, 14_000)],
            build_spans: vec![(16_000, 30_000)],
            ..CheckRun::default()
        };

        assert_eq!(slow_line(&run), None);
    }
}
