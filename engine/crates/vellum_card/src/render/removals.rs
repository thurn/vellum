//! Removing counters of any kind, or up to a number of them.

use super::Ctx;
use crate::counter::CounterKind;
use crate::effect::{Amount, Objects, Players};

impl Ctx {
    /// "Remove a counter from this creature" and "Remove up to three counters from target
    /// creature": [`crate::Effect::RemoveCounters`] of any kind, or one that may stop early.
    pub(super) fn remove_any_counters(
        &mut self,
        objects: Objects,
        kind: Option<CounterKind>,
        count: Amount,
        up_to: bool,
    ) -> Vec<String> {
        let name = kind.map_or_else(String::new, |kind| format!("{} ", kind.name()));
        let counters = match (up_to, count) {
            // "up to one counter", not "up to a counter".
            (true, Amount::Fixed(1)) => format!("one {name}counter"),
            _ => self.count_of(count, &format!("{name}counter"), &format!("{name}counters")),
        };
        let up_to = if up_to { "up to " } else { "" };
        let rest = format!("{up_to}{counters} from {}", self.each_of(objects));
        vec![self.clause(Players::You, ("remove", "removes"), |_| rest.clone())]
    }
}
