//! Where a train round's wall time went, phase by phase.
//!
//! The round's record ([`ignite_core::tipround::TipRound`]) measures commands and builds, and
//! leaves the rest as "other": Ignite's own work between commands. On release train 7
//! (December 17) a macOS round with nothing to run took 11.2 minutes, 10.0 of them "other", and
//! the record could not say which part of that work took them. A train round now also times its
//! phases in wall time, and logs them with the round's figures:
//!
//! - `listing`: listing every family at the head, with the builds that listing needs;
//! - `selecting`: scoring the listed checks and choosing the generation's obligations;
//! - `cache lookups`: asking the hub's result cache about the obligations without a verdict;
//! - `planning`: planning which checks run and asking the hub to admit them;
//! - `running`: running the admitted checks, with their builds;
//! - `recording`: restoring builds and noting the checks left without a verdict;
//! - `posting`: sending the evidence to the hub.
//!
//! What is left of the round's wall time is the round's setup before listing and anything not
//! in a phase.

use ignite_core::time::Timestamp;

use crate::server::Context;

/// The seconds each phase took, in the order the round first entered them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Phases(Vec<(&'static str, f64)>);

impl Phases {
    /// Adds the time from `since` until now to `phase`.
    pub(super) fn since(&mut self, ctx: &Context, phase: &'static str, since: Timestamp) {
        self.add(phase, ctx.clock.now().seconds_since(since).max(0.0));
    }

    fn add(&mut self, phase: &'static str, seconds: f64) {
        match self.0.iter_mut().find(|(name, _)| *name == phase) {
            Some((_, total)) => *total += seconds,
            None => self.0.push((phase, seconds)),
        }
    }

    /// The phases in minutes, and what is left of `wall_s`, or `None` when the round timed none.
    pub(super) fn summary(&self, wall_s: f64) -> Option<String> {
        if self.0.is_empty() {
            return None;
        }
        let minutes = |seconds: f64| format!("{:.1}", seconds / 60.0);
        let timed: f64 = self.0.iter().map(|(_, seconds)| seconds).sum();
        let parts: Vec<String> = self
            .0
            .iter()
            .map(|(name, seconds)| format!("{} {name}", minutes(*seconds)))
            .collect();
        Some(format!(
            "{}, {} in no phase",
            parts.join(", "),
            minutes((wall_s - timed).max(0.0))
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases_add_up_in_the_order_first_entered_and_name_the_rest() {
        let mut phases = Phases::default();
        phases.add("listing", 120.0);
        phases.add("cache lookups", 30.0);
        phases.add("listing", 60.0);
        assert_eq!(
            phases.summary(300.0).as_deref(),
            Some("3.0 listing, 0.5 cache lookups, 1.5 in no phase")
        );
        assert_eq!(Phases::default().summary(300.0), None);
    }
}
