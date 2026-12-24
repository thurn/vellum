// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Monument {4}
//! Artifact Creature — Cleric, 0/0
//!
//! Trample
//! This creature enters with three +1/+1 counters on it.
//! Whenever you cast a multicolored spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 91c13b3dec62, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampagingMonument
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
