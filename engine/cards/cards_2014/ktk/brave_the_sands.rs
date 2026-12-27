// Generated from the card store by `just card header`: notes go below the end marker.
//! Brave the Sands {1}{W}
//! Enchantment
//!
//! Creatures you control have vigilance.
//! Each creature you control can block an additional creature each combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BraveTheSands
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(permanents(creature_you_control()), 1),
            when: When::AsUsual,
        }),
    ])
    .card();
