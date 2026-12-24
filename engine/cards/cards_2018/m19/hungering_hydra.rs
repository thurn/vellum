// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungering Hydra {X}{G}
//! Creature — Hydra, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! This creature can't be blocked by more than one creature.
//! Whenever this creature is dealt damage, put that many +1/+1 counters on it. (It must survive the
//! damage to get the counters.)
// End of the generated card header.
// Provisional (unread 8b63c1d55f17, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HungeringHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        }),
    ])
    .card();
