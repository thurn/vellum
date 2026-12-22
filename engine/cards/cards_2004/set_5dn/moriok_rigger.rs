// Generated from the card store by `just card header`: notes go below the end marker.
//! Moriok Rigger {2}{B}
//! Creature — Human Rogue Rigger, 2/2
//!
//! Whenever an artifact is put into a graveyard from the battlefield, you may put a +1/+1 counter
//! on this creature.
// End of the generated card header.
// Phase draft 014b6e15028c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoriokRigger
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
            )
        },
    )
    .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();
