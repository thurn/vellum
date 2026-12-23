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
//! - Each host's reservations are priced at what its checks measured: the check CPU seconds
//!   (`verb = 'tip'`) its records show, excluding product builds (`verb = 'build'`), divided by
//!   what its verifier estimated for the checks it ran. A host whose estimates run high pays less
//!   on the next round, and one whose estimates run low pays more.
//! - When a host finishes its part of a pin, its reservation falls to what it measured (including
//!   builds) and its full-pin demand is recorded for the next pin.

use std::collections::{BTreeMap, BTreeSet};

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
/// Version of `State::prices` that excludes product build CPU (`verb = 'build'`).
pub(super) const CHECK_ONLY_PRICES: u8 = 1;

impl State {
    fn limit(&self) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        let minutes = self.status.policy.candidate.budget_cpu_minutes as f64;
        minutes * 60.0
    }

    /// Clears legacy prices that included build CPU so they do not starve a host after upgrade.
    pub(super) fn migrate_prices(&mut self) {
        if self.price_version < CHECK_ONLY_PRICES {
            self.prices.clear();
            self.price_version = CHECK_ONLY_PRICES;
        }
    }

    /// A new pin starts with a fresh allowance. Prices and demands carry over from earlier pins.
    pub(super) fn reset_allowance(&mut self, conn: &Connection) -> Result<()> {
        self.reserved.clear();
        self.status.reserved_cpu_s = 0.0;
        self.measured_cpu_s = 0.0;
        self.reserved_by.clear();
        self.estimated_by.clear();
        self.measured_by.clear();
        self.measured_checks_by.clear();
        self.attempt_base.clear();
        self.pin_demand.clear();
        self.last_record = Some(attempt::latest_record(conn)?);
        Ok(())
    }

    /// A train verifier starts another slice on the same head. Charge the old
    /// slice before clearing just this host, even if its process died without
    /// finishing. A peer may still be building under its original reservation.
    pub(super) fn settle_slice(&mut self, platform: Os) {
        self.settle_costs(platform);
        self.reserved.remove(&platform);
        self.reserved_by.remove(&platform);
        self.estimated_by.remove(&platform);
        self.measured_by.remove(&platform);
        self.measured_checks_by.remove(&platform);
        self.measured_cpu_s = self.measured_by.values().sum();
        self.status.reserved_cpu_s = self.reserved_by.values().sum();
        self.status.blocked = None;
    }

    /// The CPU seconds `platform` may reserve on this pin: the whole allowance unless
    /// `platform_shares` is set and more than one available host verifies the candidate.
    pub(super) fn share(&self, platform: Os, unavailable: &BTreeSet<Os>) -> f64 {
        let limit = self.limit();
        let candidate = &self.status.policy.candidate;
        let hosts: Vec<Os> = candidate
            .canonical_hosts
            .keys()
            .copied()
            .filter(|os| !unavailable.contains(os))
            .collect();
        if !candidate.platform_shares || hosts.len() < 2 || !hosts.contains(&platform) {
            return limit;
        }
        // Only settled full-pin demands shrink a host's weight across pins. Before a host has
        // settled its first pin, its partial build-phase reservation does not let a peer take
        // more than an equal share.
        let effective = |os: &Os| -> Option<f64> {
            let reserved = self.reserved_by.get(os).copied().unwrap_or_default();
            let pin = self.pin_demand.get(os).copied().unwrap_or_default();
            if let Some(settled) = self.demand.get(os).copied() {
                Some(settled.max(pin).max(reserved))
            } else if *os == platform {
                let current = pin.max(reserved);
                (current > 0.0).then_some(current)
            } else {
                None
            }
        };
        let known: Vec<f64> = hosts.iter().filter_map(effective).collect();
        // A host that has not settled yet is assumed to need what the others need on average.
        #[allow(clippy::cast_precision_loss)]
        let fill = if known.is_empty() {
            1.0
        } else {
            known.iter().sum::<f64>() / known.len() as f64
        };
        let weight = |os: &Os| effective(os).unwrap_or(fill);
        let total: f64 = hosts.iter().map(weight).sum();
        #[allow(clippy::cast_precision_loss)]
        let floor = SHARE_FLOOR / hosts.len() as f64;
        let fraction = |os: &Os| {
            if total > 0.0 {
                (weight(os) / total).max(floor)
            } else {
                floor
            }
        };
        let sum: f64 = hosts.iter().map(fraction).sum();
        limit * fraction(&platform) / sum
    }

    /// What `platform` pays per CPU second its verifier estimates.
    pub(super) fn price(&self, platform: Os) -> f64 {
        self.prices.get(&platform).copied().unwrap_or(1.0)
    }

    pub(super) fn reserve(
        &mut self,
        platform: Os,
        checks: &[(CheckName, f64)],
        unavailable: &BTreeSet<Os>,
    ) -> Result<Reply> {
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
            let current = (*spent - base).max(0.0) + asked;
            let pin = self.pin_demand.entry(platform).or_default();
            *pin = pin.max(current);
        }
        let share = self.share(platform, unavailable);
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
                // One indivisible check can exceed an entire train share.
                // Run it alone and charge its full cost so nothing follows it.
                let oversized = self.status.policy.train.is_some()
                    && reserved.is_empty()
                    && available > 0.0
                    && cost > share;
                if cost > available && !oversized {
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
    ///
    /// Under a train, only the hosts that verify it are charged (`Policy::train_verifiers`). The
    /// other canonical host still runs `tip` work, as a helper or sweeping `master`, but never
    /// reserves or settles a slice, so a charge to it would stay until the next pin. On December
    /// 23 cygnus swept for over two hours while only jarvis verified train 31. Its 13,999 CPU
    /// seconds passed the whole 10,800 second allowance, and the hub refused jarvis the one check
    /// the train still needed in every round.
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
            "SELECT r.machine, (SELECT name FROM machines WHERE id = r.machine),
                    sum(r.cpu_s),
                    sum(CASE WHEN r.verb = 'tip' THEN r.cpu_s ELSE 0.0 END)
             FROM records r
             WHERE r.id>?1 AND r.id<=?2 AND r.class='tip' AND r.verb IN ('tip','build')
               AND r.machine NOT LIKE 'cloud-%'
             GROUP BY r.machine",
        )?;
        let charged = if self.status.policy.train.is_some() {
            let verifiers = self.status.policy.train_verifiers();
            // An earlier version of the hub may have saved a charge to another host.
            self.reserved_by.retain(|os, _| verifiers.contains_key(os));
            self.measured_by.retain(|os, _| verifiers.contains_key(os));
            self.measured_checks_by
                .retain(|os, _| verifiers.contains_key(os));
            verifiers
        } else {
            self.status.policy.candidate.canonical_hosts.clone()
        };
        let mut rows = query.query([last, end])?;
        let mut by_host: BTreeMap<Os, (f64, f64)> = BTreeMap::new();
        let mut seconds = 0.0;
        while let Some(row) = rows.next()? {
            let name: Option<String> = row.get(1)?;
            let cpu_s: f64 = row.get(2)?;
            let check_cpu_s: f64 = row.get(3)?;
            seconds += cpu_s;
            if let Some(name) = name
                && let Some((os, _)) = charged
                    .iter()
                    .find(|(_, host)| host.eq_ignore_ascii_case(&name))
            {
                let entry = by_host.entry(*os).or_default();
                entry.0 += cpu_s;
                entry.1 += check_cpu_s;
            }
        }
        self.last_record = Some(end);
        self.measured_cpu_s += seconds;
        self.status.reserved_cpu_s = self.status.reserved_cpu_s.max(self.measured_cpu_s);
        for (os, (cpu_s, check_cpu_s)) in by_host {
            let measured = self.measured_by.entry(os).or_default();
            *measured += cpu_s;
            let checks = self.measured_checks_by.entry(os).or_default();
            *checks += check_cpu_s;
            let spent = self.reserved_by.entry(os).or_default();
            *spent = spent.max(*measured);
        }
        // A cold build on one host cannot replace the CPU still reserved
        // by another host whose checks have not reported yet.
        if self.status.policy.train.is_some() {
            self.status.reserved_cpu_s = self.reserved_by.values().sum();
        }
        Ok(())
    }

    /// Called when `platform` reports that its part of the pin is over. What its records show it
    /// spent replaces its reservation, and its check CPU (`verb = 'tip'`, excluding product
    /// builds) sets the price of its next reservations.
    pub(super) fn settle_costs(&mut self, platform: Os) {
        if let Some(pin_demand) = self.pin_demand.remove(&platform) {
            self.demand.insert(platform, pin_demand);
        }
        let Some(measured) = self
            .measured_by
            .get(&platform)
            .copied()
            .filter(|s| *s > 0.0)
        else {
            return;
        };
        let measured_checks = self
            .measured_checks_by
            .get(&platform)
            .copied()
            .unwrap_or_default();
        let estimated = self
            .estimated_by
            .get(&platform)
            .copied()
            .unwrap_or_default();
        if measured_checks > 0.0 && estimated >= PRICE_SAMPLE_S {
            self.prices.insert(
                platform,
                (measured_checks / estimated).clamp(PRICE_RANGE.0, PRICE_RANGE.1),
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
