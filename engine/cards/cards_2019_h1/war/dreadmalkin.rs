// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadmalkin {B}
//! Creature — Zombie Cat, 1/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {2}{B}, Sacrifice another creature or planeswalker: Put two +1/+1 counters on this creature.
// End of the generated card header.
// Phase draft d30745b612cc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dreadmalkin
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::sacrifice_another(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::PLANESWALKER),
        ]))],
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 2))])
    .card();
