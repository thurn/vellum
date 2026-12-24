// Generated from the card store by `just card header`: notes go below the end marker.
//! Wingsteed Rider {1}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! Flying
//! Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 6a1ecf0f58f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingsteedRider
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
