// Generated from the card store by `just card header`: notes go below the end marker.
//! Shattergang Brothers {1}{B}{R}{G}
//! Legendary Creature — Goblin Artificer, 3/3
//!
//! {2}{B}, Sacrifice a creature: Each other player sacrifices a creature.
//! {2}{R}, Sacrifice an artifact: Each other player sacrifices an artifact.
//! {2}{G}, Sacrifice an enchantment: Each other player sacrifices an enchantment.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShattergangBrothers
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .effect(&sacrifice_chosen(
            Players::EachOther(&Players::You),
            Filter::Types(Types::CREATURE),
            1,
        )),
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
        ))
        .effect(&sacrifice_chosen(
            Players::EachOther(&Players::You),
            Filter::Types(Types::ARTIFACT),
            1,
        )),
        Ability::activated(Cost::of(
            mana("{2}{G}"),
            &[CostPart::sacrifice(Filter::Types(Types::ENCHANTMENT))],
        ))
        .effect(&sacrifice_chosen(
            Players::EachOther(&Players::You),
            Filter::Types(Types::ENCHANTMENT),
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
