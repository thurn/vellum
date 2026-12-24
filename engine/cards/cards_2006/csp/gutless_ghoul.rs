// Generated from the card store by `just card header`: notes go below the end marker.
//! Gutless Ghoul {2}{B}
//! Snow Creature — Zombie, 2/2
//!
//! {1}, Sacrifice a creature: You gain 2 life.
// End of the generated card header.
// Provisional (unread a3fd39963c84, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GutlessGhoul
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&gain_life(you(), 2))])
    .card();
