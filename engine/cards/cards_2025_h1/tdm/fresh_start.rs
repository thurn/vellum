// Generated from the card store by `just card header`: notes go below the end marker.
//! Fresh Start {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets -5/-0 and loses all abilities.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreshStart
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(-5, 0),
                Modification::LoseAllAbilities,
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
