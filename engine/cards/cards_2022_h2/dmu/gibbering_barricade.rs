// Generated from the card store by `just card header`: notes go below the end marker.
//! Gibbering Barricade {2}{B}
//! Creature — Nightmare Wall, 2/4
//!
//! Defender
//! {2}{B}, Sacrifice a creature: You gain 1 life and draw a card.
// End of the generated card header.
// Provisional (unread 554a0ff08689, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GibberingBarricade
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)]))])
    .card();
