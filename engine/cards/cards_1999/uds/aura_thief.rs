// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura Thief {3}{U}
//! Creature — Illusion, 2/2
//!
//! Flying
//! When this creature dies, you gain control of all enchantments. (You don't get to move Auras.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuraThief
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&modify(
        permanents(Filter::Types(Types::ENCHANTMENT)),
        &[Modification::Control],
        Duration::Indefinite,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
