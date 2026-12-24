// Generated from the card store by `just card header`: notes go below the end marker.
//! Pheres-Band Thunderhoof {4}{G}
//! Creature — Centaur Warrior, 3/4
//!
//! Heroic — Whenever you cast a spell that targets this creature, put two +1/+1 counters on this
//! creature.
// End of the generated card header.
// Provisional (unread 8f6e14ab0e90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PheresBandThunderhoof
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .card();
