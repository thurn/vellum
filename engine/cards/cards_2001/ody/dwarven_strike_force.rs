// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Strike Force {4}{R}
//! Creature — Dwarf Berserker, 4/3
//!
//! Discard a card at random: This creature gains first strike and haste until end of turn.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenStrikeForce
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard_at_random(1)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(
                Keywords::FIRST_STRIKE.union(Keywords::HASTE),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
