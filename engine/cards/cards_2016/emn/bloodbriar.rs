// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodbriar {2}{G}
//! Creature — Plant Elemental, 2/3
//!
//! Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 6ff631455853: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bloodbriar
    .abilities(&[Ability::triggered(
        &const { Trigger::sacrifices(Players::You, vellum_card::Subject::Another(Filter::Any)) },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
