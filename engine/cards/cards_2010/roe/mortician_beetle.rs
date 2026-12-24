// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortician Beetle {B}
//! Creature — Insect, 1/1
//!
//! Whenever a player sacrifices a creature, you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread be2323cae59b, rulings, ui): `just set debt` says what is left to settle.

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
