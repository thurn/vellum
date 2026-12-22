// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortician Beetle {B}
//! Creature — Insect, 1/1
//!
//! Whenever a player sacrifices a creature, you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft be2323cae59b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorticianBeetle
    .abilities(&[Ability::triggered(
        &const {
            Trigger::sacrifices(
                Players::EachPlayer,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();
