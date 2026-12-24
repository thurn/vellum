// Generated from the card store by `just card header`: notes go below the end marker.
//! Shardmage's Rescue {W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature you control
//! As long as this Aura entered this turn, enchanted creature has hexproof.
//! Enchanted creature gets +1/+1.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShardmagesRescue
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(creature_you_control())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::EnteredThisTurn(this())),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
