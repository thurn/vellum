//! What one check of an exploration family costs, measured by the batches that ran.

use std::collections::BTreeMap;

use ignite_core::ids::CheckName;
use ignite_core::protocol::Usage;
use serde::{Deserialize, Serialize};

/// The most kinds of check kept for a family. A family whose names hold more than numbers, such
/// as one check per card, would otherwise keep an entry for each.
const MAX_KINDS: usize = 64;

/// One family's measured costs. A new measurement counts as much as all the earlier ones, so a
/// change to the family shows within a few batches.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(in crate::idle) struct Costs {
    /// CPU seconds of a check, over whole commands, so a command's start-up is shared by its
    /// checks.
    cpu: Option<f64>,
    /// Seconds of a check, over whole commands, for a kind that never ran alone.
    each: Option<f64>,
    /// Seconds a command took that ran one check, by the check's [`kind`].
    alone: BTreeMap<String, f64>,
}

/// The check's name with each run of digits replaced, so that checks which differ only in a
/// seed or a count are one kind.
fn kind(check: &CheckName) -> String {
    let mut out = String::new();
    for c in check.as_str().chars() {
        if !c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('#') {
            out.push('#');
        }
    }
    out
}

fn blend(old: Option<f64>, new: f64) -> f64 {
    old.map_or(new, |old| f64::midpoint(old, new))
}

impl Costs {
    /// Records a command that was given `checks` and finished `done` of them.
    pub(super) fn record(&mut self, checks: &[&CheckName], done: usize, usage: &Usage) {
        let took = usage.wall_s.max(usage.cpu_s);
        if done > 0 && usage.cpu_s > 0. {
            self.cpu = Some(blend(self.cpu, usage.cpu_s / done as f64));
            self.each = Some(blend(self.each, took / done as f64));
        }
        let &[check] = checks else { return };
        let kind = kind(check);
        let old = self.alone.get(&kind).copied();
        if took <= 0. || (old.is_none() && self.alone.len() >= MAX_KINDS) {
            return;
        }
        // A command cut short says only that the check takes longer than that.
        let new = if done == 0 {
            old.map_or(took, |old| old.max(took))
        } else {
            blend(old, took)
        };
        self.alone.insert(kind, new);
    }

    /// How many checks use about `cpu_s` CPU seconds; `None` before any was measured.
    pub(super) fn checks_for(&self, cpu_s: f64) -> Option<usize> {
        self.cpu.map(|each| (cpu_s / each).max(1.) as usize)
    }

    /// The seconds the family's shortest kind of check takes, if any was measured.
    pub(super) fn shortest(&self) -> Option<f64> {
        let kinds = self.alone.values().copied();
        kinds.chain(self.each).min_by(f64::total_cmp)
    }

    /// The seconds a command takes that runs `checks` one after another on one core. `None`
    /// before anything was measured.
    pub(super) fn seconds(&self, checks: &[&CheckName]) -> Option<f64> {
        checks
            .iter()
            .map(|check| self.alone.get(&kind(check)).copied().or(self.each))
            .sum()
    }
}
