// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark Reaper {2}{B}
//! Creature — Zombie, 2/3
//!
//! {3}, Sacrifice a creature or planeswalker: You gain 1 life and draw a card.
// End of the generated card header.
// Phase draft 473b5b4a973d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
