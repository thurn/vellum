// Generated from the card store by `just card header`: notes go below the end marker.
//! Satyr Hoplite {R}
//! Creature — Satyr Soldier, 1/1
//!
//! Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 7390b0d67d04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SatyrHoplite
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
