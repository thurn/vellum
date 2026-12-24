// Generated from the card store by `just card header`: notes go below the end marker.
//! Gixian Infiltrator {1}{B}
//! Creature — Phyrexian Human, 2/1
//!
//! Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 6f7af1abd76d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GixianInfiltrator
    .abilities(&[Ability::triggered(
        &const { Trigger::sacrifices(Players::You, vellum_card::Subject::Another(Filter::Any)) },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
