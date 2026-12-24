// Generated from the card store by `just card header`: notes go below the end marker.
//! Ageless Entity {3}{G}{G}
//! Creature — Elemental, 4/4
//!
//! Whenever you gain life, put that many +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (unread a5a339c1f27e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgelessEntity
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        }),
    ])
    .card();
