//! Scheduled smoke tests and full matrices verify an immutable master.
//! Their completion is independent of candidate admission and promotion.

use crate::config::Os;
use crate::ids::{CheckName, Commit};
use crate::time::Timestamp;
use serde::{Deserialize, Serialize};

pub const RESERVE_AFTER_S: f64 = 6.0 * 3600.0;
pub const REPAIR_AFTER_S: f64 = 24.0 * 3600.0;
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
/// The most cores each command and build of a sweep may use when it is past its repair deadline
/// or its latest attempt made no progress ([`Coverage::cores`]). On cygnus in December 2026 a `client-windows-test` sweep in a tree
/// without earlier builds needed 87 minutes on one core before the fourth of its five suites
/// ran its first test, so not even a [`STALLED_TURN_S`] turn finished that suite.
pub const REPAIR_CORES: u32 = 4;
/// How long a native-sweep stall ticket that a worker closed may stay closed while the sweep
/// is still overdue: one turn for the fix to be tried, plus two hours for the sweep to finish.
pub const STALL_GRACE_S: f64 = TURN_S + 2.0 * 3600.0;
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
    pub fn overdue(&self, now: Timestamp) -> f64 {
        now.seconds_since(self.due).max(0.0)
    }
    /// Whether the next attempt runs from the tip reserve on a tree a landing can reclaim,
    /// rather than as idle work, which never starts while the machine is busy.
    pub fn reserve(&self, now: Timestamp) -> bool {
        if self.schedule.reserved {
            now >= self.due
        } else {
            self.overdue(now) >= RESERVE_AFTER_S
        }
    }
    pub fn repair(&self, now: Timestamp) -> bool {
        self.overdue(now) >= REPAIR_AFTER_S
    }
    /// The most cores each command and build of an attempt that starts `now` on the tip reserve
    /// may use: one, or [`REPAIR_CORES`] past the repair deadline or after an attempt that made no
    /// progress. A command that does not finish on one core in the longest turn does not finish in
    /// the next one either. On cygnus in December 2026 a `client-windows-test` sweep that had
    /// passed three suites was still compiling the fourth on one core at the end of two
    /// [`STALLED_TURN_S`] turns, and was a day overdue before it could use more.
    pub fn cores(&self, now: Timestamp) -> u32 {
        if self.stalled || self.repair(now) {
            REPAIR_CORES
        } else {
            1
        }
    }
    /// Whether the sweep goes ahead of the host's other due sweeps: it is past its repair
    /// deadline, its latest attempt made progress and no check of it is known to fail. A repair
    /// sweep that keeps failing to finish takes ordinary turns, so it cannot make every other
    /// sweep on its host overdue. So does one with a failing check, which needs a fix rather
    /// than turns: on cygnus in December 2026 an `oracle-nightly` sweep that failed on every
    /// attempt took three turns in a row, while a `client-windows-test` sweep that was three
    /// days overdue and had no failing check waited over ten hours for one. The failure lasts
    /// until its check passes on a later commit, which the next attempt tries first.
    pub fn urgent(&self, now: Timestamp) -> bool {
        self.repair(now) && !self.stalled && !self.failing()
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
    /// ended, twice, and got more cores only once it was a day overdue.
    #[test]
    fn a_stalled_sweep_gets_more_cores_before_it_is_a_day_overdue() {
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
        assert_eq!(sweep.cores(at(TURN_S)), 1);
        sweep.stalled = true;
        assert_eq!(sweep.cores(at(TURN_S)), REPAIR_CORES);
        sweep.stalled = false;
        assert_eq!(sweep.cores(at(REPAIR_AFTER_S - 1.0)), 1);
        assert_eq!(sweep.cores(at(REPAIR_AFTER_S)), REPAIR_CORES);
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
