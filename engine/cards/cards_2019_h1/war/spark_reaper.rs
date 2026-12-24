// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark Reaper {2}{B}
//! Creature — Zombie, 2/3
//!
//! {3}, Sacrifice a creature or planeswalker: You gain 1 life and draw a card.
// End of the generated card header.
// Provisional (unread 473b5b4a973d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkReaper
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::PLANESWALKER),
        ]))],
    ))
    .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)]))])
    .card();
