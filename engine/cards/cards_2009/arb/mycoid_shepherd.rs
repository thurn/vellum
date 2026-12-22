// Generated from the card store by `just card header`: notes go below the end marker.
//! Mycoid Shepherd {1}{G}{G}{W}
//! Creature — Fungus, 5/4
//!
//! Whenever this creature or another creature you control with power 5 or greater dies, you may
//! gain 5 life.
// End of the generated card header.
// Phase draft fce962e6e7a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(5),
    ])),
);

pub static CARD: CardDef = Printed::MycoidShepherd
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &gain_life(you(), 5)))])
    .card();
