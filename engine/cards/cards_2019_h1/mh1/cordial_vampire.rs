// Generated from the card store by `just card header`: notes go below the end marker.
//! Cordial Vampire {B}{B}
//! Creature — Vampire, 1/1
//!
//! Whenever this creature or another creature dies, put a +1/+1 counter on each Vampire you
//! control.
// End of the generated card header.
// Phase draft 09e3531a6a64: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CordialVampire
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::ThisOr(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Subtype(Subtype::Vampire),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
