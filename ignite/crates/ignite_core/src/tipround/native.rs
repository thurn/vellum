//! Scheduled sweeps look for bugs with a fixed amount of CPU time a day. They are not an audit
//! that has to finish: a sweep runs the checks that have gone longest without a result, stops
//! when its day's budget is spent, and carries on from there the next day. Nothing waits for one,
//! so a sweep is never late, and no candidate or promotion depends on it.

use crate::config::Os;
use crate::ids::{CheckName, Commit};
use crate::time::Timestamp;
use serde::{Deserialize, Serialize};

pub const RESERVE_AFTER_S: f64 = 6.0 * 3600.0;
/// How long one family's sweep may hold a host's native verb while another family is due.
/// A daemon lease lasts as long: a sweep past its turn asks for the next family, and a
/// stopped matrix resumes on its pin from the checks that already passed there.
pub const TURN_S: f64 = 1800.0;
/// The turn of a sweep whose latest attempt made no progress ([`Coverage::stalled`]). A stop
/// discards the command in flight, so a sweep whose commands each take longer than a turn
/// never passes a check. On cygnus in December 2026, `client-windows-test` built the product
/// it needs for ten minutes and then compiled its Windows test binaries on one reserved core
/// for up to its 40-minute hang limit. Every 30-minute turn ended mid-command with nothing
/// stored, so the sweep stayed stalled and a day overdue. A turn this long lets a command that
/// starts within its first 50 minutes run to its hang limit and store its verdicts.
pub const STALLED_TURN_S: f64 = 3.0 * TURN_S;
/// The most cores each command and build of a sweep may use when its latest attempt made no
/// progress ([`Coverage::cores`]). On cygnus in December 2026 a `client-windows-test` sweep in a
/// tree without earlier builds needed 87 minutes on one core before the fourth of its five suites
/// ran its first test.
pub const STALLED_CORES: u32 = 4;
/// How long a sweep may keep running without one result before it is paused with a ticket, and
/// the fewest attempts that must have ended so ([`Coverage::fruitless`]). A sweep that never gets
/// a turn, because its host is off or busy, has made no attempt and is never paused.
pub const PAUSE_AFTER_S: f64 = 3.0 * 86_400.0;
pub const PAUSE_ATTEMPTS: u32 = 3;
/// A busy tree can be free when the daemon next asks for a native sweep.
pub const POLL_S: u64 = 60;
/// How long an attempt that did not finish waits before the sweep is offered again.
pub const RETRY_S: f64 = 300.0;
/// The longest wait before retrying a sweep whose attempts are stuck in a row.
pub const STUCK_RETRY_MAX_S: f64 = 4.0 * 3600.0;
/// The window over which [`Coverage::native_s`] counts the native time a sweep got.
const NATIVE_WINDOW_S: f64 = 86_400.0;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schedule {
    pub family: String,
    pub platform: Os,
    pub host: Option<String>,
    pub hours: u16,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cloud: bool,
    /// The family's `schedule_reserved`: a due sweep claims its reserved core at once.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reserved: bool,
    /// The family's `cpu_minutes` share, which a starved sweep's native time is compared with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_minutes: Option<crate::manifest::CpuMinutes>,
}

impl Schedule {
    /// Whether `other` is the same sweep: everything but the CPU share, which only describes it.
    pub fn same_sweep(&self, other: &Self) -> bool {
        Self {
            cpu_minutes: other.cpu_minutes,
            ..self.clone()
        } == *other
    }
}

/// One turn a host spent on a sweep, from its claim to its report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    pub start: Timestamp,
    pub end: Timestamp,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coverage {
    pub schedule: Schedule,
    /// A ranked subset never counts as a full matrix.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rotation: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub selected: Vec<CheckName>,
    pub due: Timestamp,
    pub verified: Option<Commit>,
    pub passed_at: Option<Timestamp>,
    pub started: Option<Timestamp>,
    pub target: Option<Commit>,
    /// The schedule's `cpu_minutes` when the sweep was pinned to `target`. The hub learns of
    /// a change to the family's declaration on master only through this share, so a pin whose
    /// share differs from the schedule's runs a declaration master has replaced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_share: Option<crate::manifest::CpuMinutes>,
    pub attempt: i64,
    pub next_try: Timestamp,
    pub measured: Option<Timestamp>,
    /// When the latest turn began. Due families take turns oldest first, so an interrupted
    /// matrix with an early deadline cannot keep later deadlines waiting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claimed: Option<Timestamp>,
    /// Whether the latest attempt made no progress: its lease ran out without a report, or it
    /// reported neither a verdict nor more passed checks than before. A sweep past its repair
    /// deadline goes ahead of the host's other due sweeps only while its attempts progress.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stalled: bool,
    /// Whether the last run on this pin made no progress because a build or the
    /// listing failed, or a listed suite ended without a verdict. A tree denial gives no new evidence about
    /// that pin. The next claim moves a stuck pin to master (see the hub's `stale_pin`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stuck: bool,
    /// How many reported attempts in a row were `stuck`. Each one after the first doubles the
    /// wait before the next retry, up to [`STUCK_RETRY_MAX_S`] (see [`Coverage::retry_after`]).
    /// An attempt that passes more checks or reaches a verdict resets it. One that found no
    /// free tree or ended with its turn leaves it as it was.
    #[serde(default, skip_serializing_if = "super::budget::is_zero")]
    pub stuck_streak: u32,
    pub passed: u32,
    /// Exploration checks that found a fault on this assignment. Each has a verdict, and its
    /// finding has a ticket of its own, so it counts toward coverage like a pass.
    #[serde(default, skip_serializing_if = "super::budget::is_zero")]
    pub found: u32,
    pub total: u32,
    pub failure: Option<String>,
    /// Why the latest attempt that was not stopped at the end of its turn did not finish: the
    /// check killed as hung and after how long, the command's setup error, or the check that
    /// failed. `None` once a sweep passes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unfinished: Option<String>,
    /// The last check, in name order, that had a result. The next run starts after it and wraps
    /// around, so the checks that have gone longest without a result run first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<CheckName>,
    /// Milliseconds of the current run's budget already spent ([`Coverage::budget_left_s`]).
    #[serde(default)]
    pub spent_ms: u64,
    /// Checks with an open repair that failed on an earlier commit. The hub fills it in the
    /// assignment only, and the sweep runs them first, so a repair is confirmed at once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retry: Vec<CheckName>,
    /// When an attempt last gave a result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_result: Option<Timestamp>,
    /// When the attempts that gave no result began, and how many there have been in a row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fruitless_since: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "super::budget::is_zero")]
    pub fruitless: u32,
    /// The ticket to fix, shrink or delete a sweep that gave no result for [`PAUSE_AFTER_S`].
    /// The sweep does not run until that ticket closes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<crate::ids::TicketId>,
    /// The turns of the last day, oldest first, so a starved sweep can say how little time
    /// it got.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub turns: Vec<Turn>,
}

impl Coverage {
    pub fn new(schedule: Schedule, now: Timestamp) -> Self {
        Self {
            schedule,
            rotation: false,
            selected: Vec::new(),
            due: now,
            verified: None,
            passed_at: None,
            started: None,
            target: None,
            pinned_share: None,
            attempt: 0,
            next_try: now,
            measured: None,
            claimed: None,
            stalled: false,
            stuck: false,
            stuck_streak: 0,
            passed: 0,
            found: 0,
            total: 0,
            failure: None,
            unfinished: None,
            cursor: None,
            spent_ms: 0,
            retry: Vec::new(),
            last_result: None,
            fruitless_since: None,
            fruitless: 0,
            paused: None,
            turns: Vec::new(),
        }
    }
    /// Record whether the latest reported attempt was `stuck`, and count it in `stuck_streak`.
    /// Call it after setting `stalled` for the same attempt.
    pub fn set_stuck(&mut self, stuck: bool) {
        self.stuck = stuck;
        if stuck {
            self.stuck_streak = self.stuck_streak.saturating_add(1);
        } else if !self.stalled {
            self.stuck_streak = 0;
        }
    }
    /// Seconds from an unfinished attempt's report until the sweep is offered again. A stuck
    /// attempt gives no verdict however soon it is retried, and the retry starts from a new pin
    /// only once `master` moves, so its retries back off: on jarvis in December 2026 a
    /// `client-interface-frame-limits` sweep that was killed at its 900-second hang limit was
    /// retried every five minutes, about 50 times and 12 core-hours a day.
    pub fn retry_after(&self, blocked: Option<Blocker>) -> f64 {
        // A tree denial spent no build time. Keep the backoff for the next real failure.
        if blocked == Some(Blocker::NoTree) && !self.schedule.cloud {
            return POLL_S as f64;
        }
        let doublings = self.stuck_streak.saturating_sub(1).min(16);
        (RETRY_S * f64::from(1u32 << doublings)).min(STUCK_RETRY_MAX_S)
    }
    /// How many checks have a verdict on this assignment.
    pub fn answered(&self) -> u32 {
        self.passed.saturating_add(self.found)
    }
    /// Seconds of its budget the current run has left, or `None` for a family that declares no
    /// `cpu_minutes`, whose run ends when every check has a result.
    pub fn budget_left_s(&self) -> Option<f64> {
        let budget = f64::from(self.schedule.cpu_minutes?) * 60.0;
        Some((budget - self.spent_ms as f64 / 1000.0).max(0.0))
    }
    /// Counts an attempt that began at `began` and gave a result, or did not, at `now`.
    pub fn count_attempt(&mut self, answered: bool, began: Timestamp, now: Timestamp) {
        if answered {
            self.last_result = Some(now);
            self.fruitless_since = None;
            self.fruitless = 0;
        } else {
            self.fruitless_since.get_or_insert(began);
            self.fruitless = self.fruitless.saturating_add(1);
        }
    }
    /// Whether the sweep has kept running for [`PAUSE_AFTER_S`] without one result.
    pub fn silent(&self, now: Timestamp) -> bool {
        self.fruitless >= PAUSE_ATTEMPTS
            && self
                .fruitless_since
                .is_some_and(|since| now.seconds_since(since) >= PAUSE_AFTER_S)
    }
    /// Whether the next attempt runs from the tip reserve on a tree a landing can reclaim,
    /// rather than as idle work, which never starts while the machine is busy.
    pub fn reserve(&self, now: Timestamp) -> bool {
        if self.schedule.reserved {
            now >= self.due
        } else {
            now.seconds_since(self.due) >= RESERVE_AFTER_S
        }
    }
    /// The most cores each command and build of an attempt on the tip reserve may use: one, or
    /// [`STALLED_CORES`] after an attempt that made no progress. A command that does not finish
    /// on one core in the longest turn does not finish in the next one either.
    pub fn cores(&self) -> u32 {
        if self.stalled { STALLED_CORES } else { 1 }
    }
    /// Whether `failure` names a check of this family, which failed and has not passed since,
    /// rather than why an attempt ended without a verdict.
    pub fn failing(&self) -> bool {
        self.failure
            .as_deref()
            .and_then(|reason| reason.split_once(':'))
            .is_some_and(|(family, _)| family == self.schedule.family)
    }
    /// Records a turn that ended `now`, dropping turns that ended over a day ago.
    pub fn end_turn(&mut self, now: Timestamp) {
        if let Some(start) = self.claimed {
            self.turns.push(Turn { start, end: now });
        }
        self.turns
            .retain(|turn| now.seconds_since(turn.end) < NATIVE_WINDOW_S);
    }
    /// Seconds of native time the sweep got in the day before `now`, counting the running turn.
    pub fn native_s(&self, now: Timestamp) -> f64 {
        let since = now.plus_seconds(-NATIVE_WINDOW_S);
        let running = self
            .claimed
            .filter(|_| self.target.is_some() && self.attempt != 0)
            .map(|start| Turn { start, end: now });
        self.turns
            .iter()
            .chain(&running)
            .map(|turn| turn.end.seconds_since(turn.start.max(since)).max(0.0))
            // An empty `sum` of floats is -0.0, which prints as "-0".
            .fold(0.0, |total, s| total + s)
    }
    /// Why the sweep has not finished, in a sentence: what stopped its latest attempt, or how
    /// much native time it got against its CPU share.
    pub fn why_unfinished(&self, now: Timestamp) -> String {
        let minutes = self.native_s(now) / 60.0;
        let share = self.schedule.cpu_minutes.map_or_else(String::new, |share| {
            format!(", against its share of {:.0} CPU minutes", f64::from(share))
        });
        let time =
            format!("It got {minutes:.0} minutes of native time in the last 24 hours{share}.");
        match &self.unfinished {
            Some(reason) => format!("The latest attempt did not finish: {reason}. {time}"),
            None => format!(
                "No attempt hung, failed or failed to start, so the sweep is short of native time. {time}"
            ),
        }
    }
    /// How long this sweep's turn and its daemon lease last: [`TURN_S`], or [`STALLED_TURN_S`]
    /// for a sweep that made no progress on its last attempt.
    pub fn turn_s(&self) -> f64 {
        if self.stalled { STALLED_TURN_S } else { TURN_S }
    }
    /// Whether a running sweep has had its turn.
    pub fn turn_over(&self, now: Timestamp) -> bool {
        self.claimed
            .is_some_and(|claimed| now.seconds_since(claimed) >= self.turn_s())
    }
    /// Whether a running sweep should stop now for another due family, when its current step (a
    /// build or a check command) began at `step`. A stop discards that step's work, so a sweep
    /// whose turn ends during a step finishes the step first, for at most [`STALLED_TURN_S`]
    /// from its claim. A step that began after the turn ended is stopped, so a matrix of short
    /// commands still yields. On cygnus in December 2026 a `client-windows-test` sweep that had
    /// passed three of its five suites spent 23 minutes of its next turn on builds, and was
    /// stopped seven minutes into compiling the fourth suite.
    pub fn yields(&self, now: Timestamp, step: Option<Timestamp>) -> bool {
        let Some(claimed) = self.claimed else {
            return false;
        };
        let in_turn = step.is_some_and(|began| began.seconds_since(claimed) < self.turn_s());
        self.turn_over(now) && (!in_turn || now.seconds_since(claimed) >= STALLED_TURN_S)
    }
}

/// A regression check with a verdict on the assigned inputs. Exploration
/// findings already have their own filing path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    pub key: crate::protocol::hub::ResultKey,
    pub output: String,
}

/// Why an attempt could not run its checks, even when there was no inventory to report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Blocker {
    NoTree,
    /// A build failed, or the family's `list` command failed or was killed as hung. The pinned
    /// commit is what failed, so the next claim moves to `master`.
    Build,
}

/// The authenticated host asks for one family. A retry keeps the master's
/// original SHA across other promotions and daemon restarts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "kebab-case")]
pub enum Request {
    Claim {
        master: Commit,
        /// The family whose sweep is still running on the host after its turn. The hub
        /// offers any other due family and never this one, whose attempt is still live.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        yielding: Option<String>,
    },
    /// Asks for a due sweep late enough to run from the tip reserve ([`Coverage::reserve`]),
    /// while the sweep of `yielding` runs as idle work. An ordinary claim would also offer a
    /// sweep that is no later than the running one.
    ClaimOverdue { master: Commit, yielding: String },
    Report {
        family: String,
        platform: Os,
        target: Commit,
        attempt: i64,
        passed: u32,
        /// Exploration checks that found a fault. Their findings were filed before this report,
        /// so they never appear in `failed` or `failures`.
        #[serde(default, skip_serializing_if = "super::budget::is_zero")]
        found: u32,
        total: u32,
        // Older hubs and cloud accounting read just the first failure.
        failed: Option<CheckName>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        failures: Vec<Failure>,
        incomplete: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        blocked: Option<Blocker>,
        /// Master may not yet include a new declaration on staging.
        #[serde(default)]
        missing_manifest: bool,
        /// The sweep was stopped, at the end of its turn or by a landing, rather than ending
        /// on its own, so `incomplete` says nothing about why it cannot finish.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        stopped: bool,
        /// The check that `Coverage::failure` names passed on this commit in this attempt, so it
        /// no longer fails. An older daemon leaves it out.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        repaired: bool,
        /// The last check with a result, counted from [`Coverage::cursor`] without a gap.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cursor: Option<CheckName>,
        /// CPU milliseconds the check commands used.
        #[serde(default)]
        cpu_ms: u64,
        /// The checks of [`Coverage::retry`] that passed or that the family no longer lists.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        cleared: Vec<CheckName>,
        /// The run tried every check, though some gave no verdict. It would only repeat them.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        finished: bool,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    pub job: Option<Coverage>,
    pub reserve: bool,
}

/// Named native systems each owe a pass. Portable matrices owe one,
/// and an any-of cross-build runs on its declared home platform.
/// One eligible verifier covers a finite exploration inventory. The order
/// of its platforms gives the preference when several hosts can run it.
pub fn schedules(
    config: &crate::config::Config,
    manifest: &crate::manifest::Manifest,
) -> Vec<Schedule> {
    let hosts = config.candidate_hosts();
    let mut schedules = Vec::new();
    for (name, declaration) in &manifest.families {
        let family = &declaration.family;
        if !family.scheduled(config) {
            continue;
        }
        if family.schedule_cloud {
            schedules.push(Schedule {
                family: name.clone(),
                platform: Os::Linux,
                host: Some("cloud".into()),
                hours: 24,
                cloud: true,
                reserved: false,
                cpu_minutes: family.cpu_minutes,
            });
            continue;
        }
        let portable = [config.portable_scheduler(name).unwrap_or(Os::Linux)];
        let eligible = |platform: Os| {
            hosts
                .get(&platform)
                .filter(|hostname| {
                    config.machine(hostname).is_some_and(|m| {
                        m.os == Some(platform)
                            && m.families.as_ref().is_none_or(|list| list.contains(name))
                    })
                })
                .cloned()
        };
        let platforms = family.platforms.tip_platforms().unwrap_or(&portable);
        if family.kind == crate::manifest::Kind::Exploration {
            // Keep the debt visible even if no canonical host can run it.
            let platform = platforms
                .iter()
                .copied()
                .find(|&os| eligible(os).is_some())
                .unwrap_or(platforms[0]);
            schedules.push(Schedule {
                family: name.clone(),
                platform,
                host: eligible(platform),
                cloud: false,
                hours: family.schedule_hours.get(),
                reserved: family.schedule_reserved,
                cpu_minutes: family.cpu_minutes,
            });
            continue;
        }
        for &platform in platforms {
            let host = eligible(platform);
            // A deferred cross-build still runs at home. A deferred OS with
            // no eligible machine has no job, but a required OS stays visible.
            if host.is_none() && family.defer_platforms.contains(&platform) {
                continue;
            }
            schedules.push(Schedule {
                family: name.clone(),
                platform,
                host,
                cloud: false,
                hours: family.schedule_hours.get(),
                reserved: family.schedule_reserved,
                cpu_minutes: family.cpu_minutes,
            });
        }
    }
    schedules
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stop discards the command in flight. A sweep whose last attempt passed nothing gets
    /// the longer turn, so a command longer than an ordinary turn can store its verdicts.
    #[test]
    fn a_stalled_sweep_keeps_its_slot_for_a_longer_turn() {
        let schedule = Schedule {
            family: "matrix".into(),
            platform: Os::Linux,
            host: Some("host".into()),
            hours: 24,
            cloud: false,
            reserved: true,
            cpu_minutes: None,
        };
        let mut sweep = Coverage::new(schedule, Timestamp::EPOCH);
        sweep.claimed = Some(Timestamp::EPOCH);
        let at = |seconds: f64| Timestamp::EPOCH.plus_seconds(seconds);
        assert!(!sweep.turn_over(at(TURN_S - 1.0)));
        assert!(sweep.turn_over(at(TURN_S)));
        sweep.stalled = true;
        assert!(!sweep.turn_over(at(TURN_S)));
        assert!(!sweep.turn_over(at(STALLED_TURN_S - 1.0)));
        assert!(sweep.turn_over(at(STALLED_TURN_S)));
    }

    /// A sweep that had passed three suites compiled the fourth on one core until its longest turn
    /// ended, twice.
    #[test]
    fn a_stalled_sweep_gets_more_cores() {
        let mut sweep = Coverage::new(matrix(None), Timestamp::EPOCH);
        assert_eq!(sweep.cores(), 1);
        sweep.stalled = true;
        assert_eq!(sweep.cores(), STALLED_CORES);
    }

    #[test]
    fn only_a_sweep_that_keeps_running_for_days_without_a_result_is_silent() {
        let at = |days: f64| Timestamp::EPOCH.plus_seconds(days * 86_400.0);
        let mut sweep = Coverage::new(matrix(None), at(0.0));
        // Its host was off, so it never ran.
        assert!(!sweep.silent(at(30.0)));
        for day in 0..3 {
            sweep.count_attempt(false, at(f64::from(day)), at(f64::from(day) + 0.1));
        }
        assert!(!sweep.silent(at(2.9)));
        assert!(sweep.silent(at(3.0)));
        sweep.count_attempt(true, at(3.0), at(3.1));
        assert!(!sweep.silent(at(9.0)));
    }

    fn matrix(cpu_minutes: Option<crate::manifest::CpuMinutes>) -> Schedule {
        Schedule {
            family: "matrix".into(),
            platform: Os::Linux,
            host: Some("host".into()),
            hours: 24,
            cloud: false,
            reserved: true,
            cpu_minutes,
        }
    }

    /// A sweep that passed three of five suites was stopped seven minutes into the fourth, and
    /// lost that work. A step under way when the turn ends now finishes, within a limit.
    #[test]
    fn a_step_under_way_when_the_turn_ends_finishes_before_the_sweep_yields() {
        let schedule = Schedule {
            family: "matrix".into(),
            platform: Os::Linux,
            host: Some("host".into()),
            hours: 24,
            cloud: false,
            reserved: true,
            cpu_minutes: None,
        };
        let mut sweep = Coverage::new(schedule, Timestamp::EPOCH);
        let at = |seconds: f64| Timestamp::EPOCH.plus_seconds(seconds);
        let during = Some(at(TURN_S - 420.0));
        assert!(!sweep.yields(at(TURN_S), during), "nothing was claimed");
        sweep.claimed = Some(Timestamp::EPOCH);
        assert!(!sweep.yields(at(TURN_S - 1.0), None));
        assert!(sweep.yields(at(TURN_S), None));
        assert!(!sweep.yields(at(TURN_S), during));
        assert!(!sweep.yields(at(STALLED_TURN_S - 1.0), during));
        assert!(sweep.yields(at(STALLED_TURN_S), during));
        // The step finished and the next one began after the turn.
        assert!(sweep.yields(at(TURN_S + 60.0), Some(at(TURN_S + 30.0))));
    }
}
