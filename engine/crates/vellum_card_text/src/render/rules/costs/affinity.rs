//! The words of affinity that a rule gives spells ("artifact spells you cast have affinity for
//! artifacts"), and of the permanents it counts.

use super::super::super::Ctx;
use super::super::super::filters::Kind;
use crate::continuous::{Governed, RuleChange, SpellCost};
use crate::effect::{Amount, Players};
use crate::filter::Filter;

impl Ctx {
    /// "Enchantment spells you cast have affinity for Auras" ([CR 702.41a]): "“Affinity
    /// for [text]” means “This spell costs {1} less to cast for each [text] you control.”" A
    /// spell with two instances counts twice.
    ///
    /// [CR 702.41a]: https://yawgatog.com/resources/magic-rules/#R70241a
    pub(in crate::render) fn affinity_for_spells(&mut self, rule: &RuleChange) -> Option<String> {
        let Governed::SpellCosts {
            spells,
            change:
                SpellCost::LessBy(Amount::Count(crate::Objects::All {
                    zone: crate::Zone::Battlefield,
                    filter: Filter::All([quality, Filter::Whose(Players::You)]),
                })),
            nth: None,
        } = rule.what
        else {
            return None;
        };
        if rule.players != Players::You {
            return None;
        }
        let spells = if spells == Filter::Any {
            "spells".to_owned()
        } else {
            let every = self.noun(spells, Kind::Spell).every(Kind::Spell, true);
            self.kinds_of_spells(&spells, &every)
        };
        let quality = self.affinity_quality(*quality);
        Some(format!("{spells} you cast have affinity for {quality}"))
    }

    /// The permanents that affinity counts: "artifacts" of "affinity for artifacts".
    pub(super) fn affinity_quality(&mut self, permanents: Filter) -> String {
        self.noun(permanents, Kind::Permanent)
            .plural(Kind::Permanent)
    }
}

/// Undaunted's whole ability, with reminder text when requested.
pub(in crate::render) fn undaunted_line(
    ability: &crate::ability::Ability,
    reminder: bool,
) -> Option<String> {
    if !ability.is_undaunted() {
        return None;
    }
    Some(if reminder {
        "Undaunted (This spell costs {1} less to cast for each opponent.)".to_owned()
    } else {
        "Undaunted".to_owned()
    })
}
