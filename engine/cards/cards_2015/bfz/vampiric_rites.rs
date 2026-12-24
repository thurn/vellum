// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampiric Rites {B}
//! Enchantment
//!
//! {1}{B}, Sacrifice a creature: You gain 1 life and draw a card.
// End of the generated card header.
// Provisional (unread 5c2a3fc52650, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampiricRites
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)]))])
    .card();
