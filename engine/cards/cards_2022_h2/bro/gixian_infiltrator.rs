// Generated from the card store by `just card header`: notes go below the end marker.
//! Gixian Infiltrator {1}{B}
//! Creature — Phyrexian Human, 2/1
//!
//! Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 6f7af1abd76d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GixianInfiltrator
    .abilities(&[Ability::triggered(
        &const { Trigger::sacrifices(Players::You, vellum_card::Subject::Another(Filter::Any)) },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
