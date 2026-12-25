// Generated from the card store by `just card header`: notes go below the end marker.
//! Curious Inquiry {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has "Whenever this creature deals combat damage to a player,
//! investigate." (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::CuriousInquiry
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
