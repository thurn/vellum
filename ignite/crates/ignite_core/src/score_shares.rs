//! Rank the whole family before selecting a prefix. Missing history grants
//! a new check its peers' median value, even if the family has no catches.
use super::{BILLIONS_PER_CPU_SECOND as RATE, ProductCatch};
use crate::gate::GateCheck;
use crate::ids::CheckName;
use crate::time::Timestamp;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    pub value: f64,
    pub seconds: f64,
    pub limit: f64,
}

const MONTH: f64 = 30.0 * 86_400.0;

pub fn catches(records: &[ProductCatch], now: Timestamp) -> BTreeMap<&CheckName, u32> {
    let mut counts = BTreeMap::new();
    for catch in records {
        if (0.0..MONTH).contains(&now.seconds_since(catch.at)) {
            *counts.entry(&catch.check).or_default() += 1;
        }
    }
    counts
}

/// A check's value per CPU second: its own product catches in 30 days, plus a prior of 20 runs
/// at the family's failure rate, scaled by `lift` (where the family's catches fell among checks
/// like this one, see [`lifts`]) and by the family's declared `severity` (a rules-engine bug
/// outweighs a two-pixel overlap). Live selection and the gate rank by it.
pub fn value(catches: u32, family_rate: f64, lift: f64, severity: f64, seconds: f64) -> f64 {
    severity * (f64::from(catches) + 20. * family_rate * lift) / seconds
}

/// The pseudo-count of checks that pulls each part's catch rate toward the family's in
/// [`lifts`]. A part shared by 20 checks with one catch among them counts about half its own
/// rate and half the family's; the windows of an interface family, each shared by thousands
/// of checks, keep nearly their own rate.
pub const PART_PRIOR_CHECKS: f64 = 20.;

/// How much more likely than the family's average each check is to catch a product defect,
/// pooled over the parts of its name. Per-check catches are too sparse to rank by: from Nov 30
/// to Dec 17, 73 interface defects each failed a median of 2 of about 283,000 checks, so nearly
/// every check had none. They cluster by the parts of the name after the family
/// (`<subject>/<moment>/<seat>/<window>`), most by the window. For each `/`-separated position,
/// the check's part there has a catch rate per check among the *other* listed checks sharing
/// it, `(catches + k × family) / (checks + k)` with `k` = [`PART_PRIOR_CHECKS`] and `family`
/// the family's catches per listed check. Leaving the check itself out keeps its own catches,
/// which `value` adds, from counting twice, and gives a part no other check shares the family's
/// rate. The check's lift is the product of its parts' rates over the family's (the parts are
/// taken as independent), rescaled so the family's lifts average 1: pooling moves the family's
/// prior between its checks and never changes its total. A family without catches, or whose
/// names have no `/`, gets 1 everywhere, which is the value before pooling.
pub fn lifts(names: &[&CheckName], counts: &BTreeMap<&CheckName, u32>) -> Vec<f64> {
    let parts: Vec<Vec<&str>> = names
        .iter()
        .map(|name| {
            let rest = name.as_str().split_once(':').map_or("", |(_, rest)| rest);
            rest.split('/').collect()
        })
        .collect();
    let own: Vec<f64> = names
        .iter()
        .map(|name| f64::from(counts.get(name).copied().unwrap_or_default()))
        .collect();
    let total: f64 = own.iter().sum();
    let ones = vec![1.; names.len()];
    if total <= 0. || parts.iter().all(|p| p.len() < 2) {
        return ones;
    }
    #[allow(clippy::cast_precision_loss)]
    let family = total / names.len() as f64;
    // (position, part) -> (catches, checks) over the listed checks.
    let mut shared: BTreeMap<(usize, &str), (f64, f64)> = BTreeMap::new();
    for (p, n) in parts.iter().zip(&own) {
        for (position, part) in p.iter().enumerate() {
            let entry = shared.entry((position, *part)).or_default();
            entry.0 += n;
            entry.1 += 1.;
        }
    }
    let k = PART_PRIOR_CHECKS;
    let mut lifts: Vec<f64> = parts
        .iter()
        .zip(&own)
        .map(|(p, n)| {
            p.iter()
                .enumerate()
                .map(|(position, part)| {
                    let (catches, checks) = shared[&(position, *part)];
                    let rate = (catches - n + k * family) / (checks - 1. + k);
                    rate / family
                })
                .product()
        })
        .collect();
    #[allow(clippy::cast_precision_loss)]
    let mean = lifts.iter().sum::<f64>() / lifts.len() as f64;
    if !(mean.is_finite() && mean > 0.) {
        return ones;
    }
    for lift in &mut lifts {
        *lift /= mean;
    }
    lifts
}

fn seconds(c: &GateCheck) -> f64 {
    let run = c
        .history
        .as_ref()
        .map_or(c.family_median_cost, |h| h.median_cost);
    (run.billions(RATE) / RATE).max(0.000_001)
}

/// The fleet simulator estimates a listing from the family's least expensive
/// command. Use that same estimate when no measured listing is available. `severity` is the
/// family's declared weight (1 unless its manifest sets one).
pub fn rank(
    family: &mut [&mut GateCheck],
    limit: f64,
    listing: Option<f64>,
    counts: &BTreeMap<&CheckName, u32>,
    severity: f64,
) {
    let Some(first) = family.first() else { return };
    let startup = first.family_startup.billions(RATE) / RATE;
    let listing = listing.unwrap_or_else(|| {
        family
            .iter()
            .map(|c| seconds(c))
            .min_by(f64::total_cmp)
            .unwrap_or(0.)
            + startup
    });
    let overhead = (listing + startup) / f64::from(u32::try_from(family.len()).unwrap_or(u32::MAX));
    let lifts = lifts(&family.iter().map(|c| &c.check).collect::<Vec<_>>(), counts);
    let mut known = Vec::new();
    for (c, lift) in family.iter_mut().zip(lifts) {
        let seconds = seconds(c) + overhead;
        let n = counts.get(&c.check).copied().unwrap_or_default();
        let value = value(n, c.family_rate, lift, severity, seconds);
        if c.history.is_some() {
            known.push(value);
        }
        c.share = Some(Share {
            value,
            seconds,
            limit,
        });
    }
    if !known.is_empty() {
        known.sort_unstable_by(f64::total_cmp);
        let median = f64::midpoint(known[(known.len() - 1) / 2], known[known.len() / 2]);
        for c in family.iter_mut().filter(|c| c.history.is_none()) {
            c.share.as_mut().unwrap().value = median;
        }
    }
}

/// Reserve mandatory work first. Once a family's ranked prefix fills its
/// share, lower-valued checks wait even if one could fit in the remainder.
pub fn overflow<'a>(
    checks: impl Iterator<Item = &'a GateCheck>,
    forced: impl Fn(&GateCheck) -> bool,
) -> BTreeSet<CheckName> {
    let mut ranked: Vec<_> = checks
        .filter_map(|c| Some((c, c.share?, forced(c))))
        .collect();
    ranked.sort_by(|(a, x, f), (b, y, g)| {
        g.cmp(f)
            .then_with(|| y.value.total_cmp(&x.value))
            .then_with(|| b.history.is_none().cmp(&a.history.is_none()))
            .then(a.check.cmp(&b.check))
    });
    let mut used = BTreeMap::new();
    let mut after = BTreeSet::new();
    for (c, s, must) in ranked {
        let spent = used.entry(c.check.family()).or_insert(0.);
        *spent += s.seconds;
        if !must && *spent > s.limit + 1e-9 {
            after.insert(c.check.clone());
        }
    }
    after
}

/// Discovery uses only complete, bounded history. A missing reply from an
/// older hub calls for the adapter's conservative fallback.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StageHistory {
    pub failed_30d: BTreeSet<String>,
    pub scores: BTreeMap<String, f64>,
    #[serde(default)]
    pub changed_paths: BTreeSet<String>,
    #[serde(default)]
    pub required: BTreeSet<String>,
}

#[cfg(test)]
#[path = "score_shares_tests.rs"]
mod tests;
