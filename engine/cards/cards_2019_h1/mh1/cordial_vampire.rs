// Generated from the card store by `just card header`: notes go below the end marker.
//! Cordial Vampire {B}{B}
//! Creature — Vampire, 1/1
//!
//! Whenever this creature or another creature dies, put a +1/+1 counter on each Vampire you
//! control.
// End of the generated card header.
// Provisional (unread 09e3531a6a64, rulings, ui): `just set debt` says what is left to settle.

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
