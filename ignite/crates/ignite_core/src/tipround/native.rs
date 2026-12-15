//! Scheduled smoke tests and full matrices verify an immutable master.
//! Their completion is independent of candidate admission and promotion.

use crate::config::Os;
use crate::ids::{CheckName, Commit};
use crate::time::Timestamp;
use serde::{Deserialize, Serialize};

pub const RESERVE_AFTER_S: f64 = 6.0 * 3600.0;
pub const REPAIR_AFTER_S: f64 = 24.0 * 3600.0;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Schedule {
    pub family: String,
    pub platform: Os,
    pub host: Option<String>,
    pub hours: u16,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cloud: bool,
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
    pub attempt: i64,
    pub next_try: Timestamp,
    pub measured: Option<Timestamp>,
    pub passed: u32,
    pub total: u32,
    pub failure: Option<String>,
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
            attempt: 0,
            next_try: now,
            measured: None,
            passed: 0,
            total: 0,
            failure: None,
        }
    }
    pub fn overdue(&self, now: Timestamp) -> f64 {
        now.seconds_since(self.due).max(0.0)
    }
    pub fn reserve(&self, now: Timestamp) -> bool {
        self.overdue(now) >= RESERVE_AFTER_S
    }
    pub fn repair(&self, now: Timestamp) -> bool {
        self.overdue(now) >= REPAIR_AFTER_S
    }
}

/// The authenticated host asks for one family. A retry keeps the master's
/// original SHA across other promotions and daemon restarts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "kebab-case")]
pub enum Request {
    Claim {
        master: Commit,
    },
    Report {
        family: String,
        platform: Os,
        target: Commit,
        attempt: i64,
        passed: u32,
        total: u32,
        failed: Option<CheckName>,
        incomplete: Option<String>,
        /// Master may not yet include a new declaration on staging.
        #[serde(default)]
        missing_manifest: bool,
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
            });
        }
    }
    schedules
}
