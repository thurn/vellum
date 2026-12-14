//! How a candidate's CPU allowance is divided between its canonical hosts and priced.
//!
//! On 2026-12-13 one candidate held `master` for more than ten hours. The 180 CPU-minute
//! allowance was one number for both platforms, and jarvis reserved first: it asked for 78,904
//! macOS checks priced at 10,800 CPU seconds and took the whole allowance, so cygnus was refused
//! its first Linux check in every round and no candidate could promote. The price was also wrong:
//! the hub's records showed those checks used 3,879 CPU seconds, about a third of the estimate,
//! and the hub only ever raised a reservation to what it measured.
//!
//! - With `[candidate] platform_shares`, each canonical host may reserve only its share of the
//!   allowance. Shares follow the cost of the checks each host last asked for, and each is at
//!   least a quarter of an equal split, so neither host can take the whole allowance.
//! - Each host's reservations are priced at what its checks measured: the CPU seconds its
//!   records show, divided by what its verifier estimated for the checks it ran. A host whose
//!   estimates run high pays less on the next round, and one whose estimates run low pays more.
//! - When a host finishes its part of a pin, its reservation falls to what it measured.

use std::collections::BTreeMap;

use rusqlite::Connection;

use ignite_core::config::Os;
use ignite_core::ids::CheckName;
use ignite_core::tipround::shared::Reply;

use super::{Result, State, StoreError, attempt};

/// The smallest estimate, in CPU seconds, whose measured cost sets a host's price. A few checks
/// are mostly build and listing overhead and say little about the price of the next thousand.
const PRICE_SAMPLE_S: f64 = 60.0;
/// The bounds on a price, as a multiple of the verifier's estimate.
const PRICE_RANGE: (f64, f64) = (0.05, 20.0);
/// Each host's smallest share, as a fraction of an equal split of the allowance.
const SHARE_FLOOR: f64 = 0.25;

impl State {
    fn limit(&self) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        let minutes = self.status.policy.candidate.budget_cpu_minutes as f64;
        minutes * 60.0
    }

    /// A new pin starts with a fresh allowance. Prices and demands carry over from earlier pins.
    pub(super) fn reset_allowance(&mut self, conn: &Connection) -> Result<()> {
        self.reserved.clear();
        self.status.reserved_cpu_s = 0.0;
        self.measured_cpu_s = 0.0;
        self.reserved_by.clear();
        self.estimated_by.clear();
        self.measured_by.clear();
        self.attempt_base.clear();
        self.last_record = Some(attempt::latest_record(conn)?);
        Ok(())
    }

    /// The CPU seconds `platform` may reserve on this pin: the whole allowance unless
    /// `platform_shares` is set and more than one host verifies the candidate.
    pub(super) fn share(&self, platform: Os) -> f64 {
        let limit = self.limit();
        let candidate = &self.status.policy.candidate;
        let hosts = &candidate.canonical_hosts;
        if !candidate.platform_shares || hosts.len() < 2 || !hosts.contains_key(&platform) {
            return limit;
        }
        let known: Vec<f64> = hosts
            .keys()
            .filter_map(|os| self.demand.get(os).copied())
            .collect();
        // A host that has not asked yet is assumed to need what the others need on average.
        #[allow(clippy::cast_precision_loss)]
        let fill = if known.is_empty() {
            1.0
        } else {
            known.iter().sum::<f64>() / known.len() as f64
        };
        let weight = |os: &Os| self.demand.get(os).copied().unwrap_or(fill);
        let total: f64 = hosts.keys().map(weight).sum();
        #[allow(clippy::cast_precision_loss)]
        let floor = SHARE_FLOOR / hosts.len() as f64;
        let fraction = |os: &Os| {
            if total > 0.0 {
                (weight(os) / total).max(floor)
            } else {
                floor
            }
        };
        let sum: f64 = hosts.keys().map(fraction).sum();
        limit * fraction(&platform) / sum
    }

    /// What `platform` pays per CPU second its verifier estimates.
    pub(super) fn price(&self, platform: Os) -> f64 {
        self.prices.get(&platform).copied().unwrap_or(1.0)
    }

    pub(super) fn reserve(&mut self, platform: Os, checks: &[(CheckName, f64)]) -> Result<Reply> {
        if checks.iter().any(|(_, s)| !s.is_finite() || *s < 0.0) {
            return Err(StoreError::Rejected(
                "invalid candidate CPU reservation".into(),
            ));
        }
        let limit = self.limit();
        let price = self.price(platform);
        // On a retry the cache may have filled in some of the old misses. A
        // different check of equal cost must still pay for its own reservation.
        let reserved = self.reserved.entry(platform).or_default();
        let spent = self.reserved_by.entry(platform).or_default();
        if !checks.is_empty() {
            let asked: f64 = checks
                .iter()
                .filter(|(name, _)| !reserved.contains(name))
                .map(|(_, cpu_s)| cpu_s * price)
                .sum();
            let base = self
                .attempt_base
                .get(&platform)
                .copied()
                .unwrap_or_default();
            self.demand
                .insert(platform, (*spent - base).max(0.0) + asked);
        }
        let share = self.share(platform);
        let reserved = self.reserved.entry(platform).or_default();
        let spent = self.reserved_by.entry(platform).or_default();
        let estimated = self.estimated_by.entry(platform).or_default();
        let mut reply = Reply::default();
        for (name, cpu_s) in checks {
            if !reserved.contains(name) {
                let cost = cpu_s * price;
                let available = (limit - self.status.reserved_cpu_s)
                    .min(share - *spent)
                    .max(0.0);
                if cost > available {
                    let reason = format!(
                        "{name} on {platform} needs {cost:.1} CPU seconds with {available:.1} left"
                    );
                    self.status.blocked = Some(reason.clone());
                    reply.shortfall = Some(reason);
                    break;
                }
                reserved.insert(name.clone());
                self.status.reserved_cpu_s += cost;
                *spent += cost;
                *estimated += cpu_s;
            }
            reply.admitted += 1;
        }
        Ok(reply)
    }

    /// Reservations predict the cost of work still in flight. A cold build can
    /// exceed that estimate. Before admitting more work, use actual CPU already
    /// consumed as a lower bound, including probes of other commits in the round.
    pub(super) fn observe_costs(&mut self, conn: &Connection) -> Result<()> {
        let Some(last) = self.last_record else {
            return Ok(());
        };
        let end: i64 = conn.query_row(
            "SELECT coalesce(max(id),?1) FROM records WHERE id>?1",
            [last],
            |r| r.get(0),
        )?;
        let mut query = conn.prepare_cached(
            "SELECT r.machine, (SELECT name FROM machines WHERE id = r.machine), sum(r.cpu_s)
             FROM records r
             WHERE r.id>?1 AND r.id<=?2 AND r.class='tip' AND r.verb IN ('tip','build')
               AND r.machine NOT LIKE 'cloud-%'
             GROUP BY r.machine",
        )?;
        let mut rows = query.query([last, end])?;
        let mut by_host: BTreeMap<Os, f64> = BTreeMap::new();
        let mut seconds = 0.0;
        while let Some(row) = rows.next()? {
            let name: Option<String> = row.get(1)?;
            let cpu_s: f64 = row.get(2)?;
            seconds += cpu_s;
            if let Some(name) = name
                && let Some((os, _)) = self
                    .status
                    .policy
                    .candidate
                    .canonical_hosts
                    .iter()
                    .find(|(_, host)| host.eq_ignore_ascii_case(&name))
            {
                *by_host.entry(*os).or_default() += cpu_s;
            }
        }
        self.last_record = Some(end);
        self.measured_cpu_s += seconds;
        self.status.reserved_cpu_s = self.status.reserved_cpu_s.max(self.measured_cpu_s);
        for (os, cpu_s) in by_host {
            let measured = self.measured_by.entry(os).or_default();
            *measured += cpu_s;
            let spent = self.reserved_by.entry(os).or_default();
            *spent = spent.max(*measured);
        }
        Ok(())
    }

    /// Called when `platform` reports that its part of the pin is over. What its records show it
    /// spent replaces its reservation, and sets the price of its next reservations.
    pub(super) fn settle_costs(&mut self, platform: Os) {
        let Some(measured) = self
            .measured_by
            .get(&platform)
            .copied()
            .filter(|s| *s > 0.0)
        else {
            return;
        };
        let estimated = self
            .estimated_by
            .get(&platform)
            .copied()
            .unwrap_or_default();
        if estimated >= PRICE_SAMPLE_S {
            self.prices.insert(
                platform,
                (measured / estimated).clamp(PRICE_RANGE.0, PRICE_RANGE.1),
            );
        }
        let spent = self.reserved_by.entry(platform).or_default();
        let released = (*spent - measured).max(0.0);
        *spent = measured;
        self.status.reserved_cpu_s =
            (self.status.reserved_cpu_s - released).max(self.measured_cpu_s);
    }
}

#[cfg(test)]
#[path = "candidate_shares_tests.rs"]
mod tests;
