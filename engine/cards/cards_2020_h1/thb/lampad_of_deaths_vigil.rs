// Generated from the card store by `just card header`: notes go below the end marker.
//! Lampad of Death's Vigil {1}{B}
//! Enchantment Creature — Nymph, 1/3
//!
//! {1}, Sacrifice a creature: Each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread b62aee79cbf1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LampadOfDeathsVigil
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
