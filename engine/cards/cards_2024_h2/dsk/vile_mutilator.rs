// Generated from the card store by `just card header`: notes go below the end marker.
//! Vile Mutilator {5}{B}{B}
//! Creature — Demon, 6/5
//!
//! As an additional cost to cast this spell, sacrifice a creature or enchantment.
//! Flying, trample
//! When this creature enters, each opponent sacrifices a nontoken enchantment of their choice, then
//! sacrifices a nontoken creature of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VileMutilator
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::CREATURE.union(Types::ENCHANTMENT),
    ))])
    .abilities(&[when_enters(&sequence(&[
        sacrifice_chosen(
            each_opponent(),
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Not(&Filter::Token),
            ]),
            1,
        ),
        sacrifice_chosen(
            each_opponent(),
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
            1,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
