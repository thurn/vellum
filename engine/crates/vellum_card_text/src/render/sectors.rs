//! What cards say of the sectors that space sculptor divides the battlefield into.

use crate::effect::{Effect, Objects};
use crate::{KeywordEffect, Regeneration};

use super::Ctx;

/// "Creatures in each sector can be blocked this turn only by creatures in the same sector", with
/// `when` " this turn" or nothing.
pub(super) fn same_sector_blocks(when: &str) -> String {
    format!("creatures in each sector can be blocked{when} only by creatures in the same sector")
}

impl Ctx {
    /// "Put a +1/+1 counter on each creature in the sector of your choice." and "Destroy all
    /// creatures in the sector of your choice.": the choice of a sector and the one instruction
    /// about its creatures.
    pub(super) fn sector_of_your_choice(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [Effect::Keyword(KeywordEffect::ChooseSector), then] = effects else {
            return None;
        };
        let clause = match *then {
            Effect::AddCounters {
                objects: Objects::Those,
                kind,
                count,
            } => {
                let name = kind.name();
                let counters = self.count_of(
                    count,
                    &format!("{name} counter"),
                    &format!("{name} counters"),
                );
                format!("put {counters} on each creature in the sector of your choice")
            }
            Effect::Destroy {
                objects: Objects::Those,
                regeneration: Regeneration::Allowed,
            } => "destroy all creatures in the sector of your choice".to_owned(),
            _ => return None,
        };
        Some(vec![clause])
    }
}
