//! Audit balances are measured in CPU seconds. Queue time and cache hits buy no credit.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::time::Timestamp;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Audits {
    /// Zero turns off both kinds of work, including on a daemon already running.
    pub persistent_percent: f64,
    pub nightly_cloud_cpu_hours: f64,
    pub differential_families: Vec<String>,
    pub ui_families: Vec<String>,
}

impl Default for Audits {
    fn default() -> Self {
        Self {
            persistent_percent: 0.0,
            nightly_cloud_cpu_hours: 60.0,
            differential_families: Vec::new(),
            ui_families: Vec::new(),
        }
    }
}

impl Audits {
    pub fn enabled(&self) -> bool {
        self.persistent_percent > 0.0
    }

    pub(crate) fn is_default(&self) -> bool {
        self == &Self::default()
    }

    pub fn families(&self) -> impl Iterator<Item = &String> {
        self.differential_families.iter().chain(&self.ui_families)
    }

    pub(crate) fn validate(&self) -> Result<(), (String, String)> {
        let mut seen = BTreeSet::new();
        let bad = if !(0.0..=100.0).contains(&self.persistent_percent) {
            "persistent_percent must lie between zero and 100"
        } else if !self.nightly_cloud_cpu_hours.is_finite() || self.nightly_cloud_cpu_hours < 0.0 {
            "nightly_cloud_cpu_hours must be finite and nonnegative"
        } else if self
            .families()
            .any(|family| family.trim().is_empty() || !seen.insert(family))
        {
            "each active family needs a distinct name"
        } else if seen.len() > 6 {
            "the 15% minimum permits at most six active families"
        } else {
            return Ok(());
        };
        Err(("audits".to_owned(), bad.to_owned()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Lane {
    Omitted,
    Differential,
    Ui,
    Matrix,
}

impl Lane {
    pub const ALL: [Self; 3] = [Self::Omitted, Self::Differential, Self::Ui];

    pub fn share(self) -> f64 {
        match self {
            Self::Matrix => 0.,
            Self::Omitted => 0.50,
            Self::Differential | Self::Ui => 0.25,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Budget {
    pub sampled_at: Option<Timestamp>,
    /// Positive balances are unpaid. Work exceeding the current balance earns future credit.
    pub due: [f64; 3],
    /// Oldest unpaid second per lane. Partial repayment advances it in first-in first-out order.
    pub since: [Option<Timestamp>; 3],
}

impl Budget {
    /// Accrue only for `lanes`, those with work this machine could run at this commit. A lane
    /// with nothing to run owes nothing, so its unpaid debt is dropped. The omitted-check lane
    /// has no samples until a promotion saves the list of checks its gate skipped. On
    /// 2026-12-13 that lane accrued debt for hours of a frozen `master` while no sample
    /// existed to pay it with.
    pub fn accrue(&mut self, policy: &Audits, now: Timestamp, cores: u32, lanes: &[Lane]) {
        if !policy.enabled() {
            *self = Self::default();
            return;
        }
        let last = self.sampled_at.replace(now).unwrap_or(now);
        let elapsed = now.seconds_since(last).max(0.0);
        for lane in Lane::ALL {
            let i = lane as usize;
            if !lanes.contains(&lane) {
                // Nothing to run means nothing owed, but earned credit is kept.
                self.due[i] = self.due[i].min(0.0);
                self.since[i] = None;
                continue;
            }
            let rate = f64::from(cores) * policy.persistent_percent * lane.share() / 100.0;
            self.due[i] += elapsed * rate;
            if rate > 0.0 && self.due[i] > 0.0 && self.since[i].is_none() {
                self.since[i] = Some(now.plus_seconds(-self.due[i] / rate));
            }
        }
    }

    /// Charge only a measured command. A preemption leaves the balance available for retry.
    pub fn charge(&mut self, lane: Lane, cpu_s: f64, now: Timestamp) {
        if cpu_s <= 0.0 || !cpu_s.is_finite() {
            return;
        }
        let i = lane as usize;
        let before = self.due[i];
        self.due[i] -= cpu_s;
        self.since[i] = self.since[i]
            .filter(|_| self.due[i] > 0.0)
            .map(|start| start.plus_seconds(now.seconds_since(start).max(0.0) * cpu_s / before));
    }

    pub fn overdue(&self, now: Timestamp) -> bool {
        self.since
            .iter()
            .flatten()
            .any(|at| now.seconds_since(*at) > 86_400.0)
    }

    /// Try all indebted lanes. A platform may have no omitted checks at this commit.
    pub fn order(&self) -> Vec<Lane> {
        let mut lanes = Lane::ALL;
        let debt = |lane: Lane| self.due[lane as usize] / lane.share();
        lanes.sort_by(|a, b| debt(*b).total_cmp(&debt(*a)));
        lanes
            .into_iter()
            .filter(|lane| self.due[*lane as usize] >= 1.0)
            .collect()
    }
}

pub struct Yield {
    pub family: String,
    pub distinct_products: u32,
    pub cpu_s: f64,
}

/// Distinct confirmed bugs per CPU hour. One observation seeds a new arm and a floor keeps
/// even an unproductive family measured. The old idle policy still uses instructions.
pub fn nightly_shares(yields: &[Yield]) -> Vec<(String, f64)> {
    let rates = yields
        .iter()
        .map(|y| {
            if y.cpu_s > 0. {
                f64::from(y.distinct_products) * 3600. / y.cpu_s
            } else {
                0.
            }
        })
        .collect();
    yields
        .iter()
        .map(|y| y.family.clone())
        .zip(super::divide(rates, 0.15))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preemption_preserves_the_debt_across_a_restart_and_a_single_key_disables_it() {
        let mut policy = Audits {
            persistent_percent: 2.0,
            ..Audits::default()
        };
        let mut budget = Budget::default();
        let start = Timestamp::EPOCH;
        budget.accrue(&policy, start, 10, &Lane::ALL);
        budget.accrue(&policy, start.plus_seconds(100.0), 10, &Lane::ALL);
        for (actual, expected) in budget.due.into_iter().zip([10., 5., 5.]) {
            assert!((actual - expected).abs() < 1e-10);
        }
        let now = start.plus_seconds(86_401.0);
        budget.charge(Lane::Omitted, 0.0, now);
        let mut budget: Budget =
            serde_json::from_str(&serde_json::to_string(&budget).unwrap()).unwrap();
        budget.accrue(&policy, now, 10, &Lane::ALL);
        assert!(budget.overdue(now));
        assert_eq!(budget.order(), Lane::ALL);
        for lane in Lane::ALL {
            budget.charge(lane, 2.0, now);
        }
        assert!(!budget.overdue(now));
        budget.charge(Lane::Omitted, 10_000., now);
        assert!(!budget.order().contains(&Lane::Omitted));
        policy.persistent_percent = 0.0;
        budget.accrue(&policy, now, 10, &Lane::ALL);
        assert_eq!(budget, Budget::default());
    }

    #[test]
    fn nightly_yield_uses_confirmations_and_cpu_time_with_a_floor() {
        let yields = [("a", 8, 1.), ("b", 8, 2.), ("c", 0, 200.), ("d", 0, 50.)].map(
            |(family, distinct_products, hours)| Yield {
                family: family.into(),
                distinct_products,
                cpu_s: hours * 3600.,
            },
        );
        let shares = nightly_shares(&yields);
        assert!((shares[0].1 / shares[1].1 - 2.).abs() < 1e-10);
        assert!((shares[2].1 - 0.15).abs() < 1e-10);
        assert!((shares[3].1 - 0.15).abs() < 1e-10);
        assert!((shares.iter().map(|s| s.1).sum::<f64>() - 1.).abs() < 1e-10);
    }
}
