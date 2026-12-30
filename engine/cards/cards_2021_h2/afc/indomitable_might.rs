// Generated from the card store by `just card header`: notes go below the end marker.
//! Indomitable Might {3}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +3/+3.
//! Enchanted creature's controller may have it assign its combat damage as though it weren't
//! blocked.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndomitableMight
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::rule_change(&assigns_combat_damage(
            Objects::AttachedTo,
            Assigns::AsThoughUnblocked,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
