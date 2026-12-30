// Generated from the card store by `just card header`: notes go below the end marker.
//! Animate Wall {W}
//! Enchantment — Aura
//!
//! Enchant Wall
//! Enchanted Wall can attack as though it didn't have defender.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnimateWall
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Subtype(Subtype::Wall))),
        Ability::rule_change(&attack_despite_defender(Objects::AttachedTo)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
