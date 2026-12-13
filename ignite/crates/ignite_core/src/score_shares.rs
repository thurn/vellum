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

/// Both historical replay and live selection rank checks by the same
/// prior and CPU estimate, including the share of discovery and startup.
pub fn value(catches: u32, family_rate: f64, seconds: f64) -> f64 {
    (f64::from(catches) + 20. * family_rate) / seconds
}

fn seconds(c: &GateCheck) -> f64 {
    let run = c
        .history
        .as_ref()
        .map_or(c.family_median_cost, |h| h.median_cost);
    (run.billions(RATE) / RATE).max(0.000_001)
}

/// The fleet simulator estimates a listing from the family's least expensive
/// command. Use that same estimate when no measured listing is available.
pub fn rank(
    family: &mut [&mut GateCheck],
    limit: f64,
    listing: Option<f64>,
    counts: &BTreeMap<&CheckName, u32>,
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
    let mut known = Vec::new();
    for c in &mut *family {
        let seconds = seconds(c) + overhead;
        let n = counts.get(&c.check).copied().unwrap_or_default();
        let value = value(n, c.family_rate, seconds);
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
