// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnbringer Charioteers {2}{W}{W}
//! Creature — Human Soldier, 2/4
//!
//! Flying, lifelink
//! Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 7db060475e8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnbringerCharioteers
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
