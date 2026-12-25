// Generated from the card store by `just card header`: notes go below the end marker.
//! Take Flight {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+0 and has flying and "Whenever this creature attacks, draw a card."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TakeFlight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[whenever_attacks(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
