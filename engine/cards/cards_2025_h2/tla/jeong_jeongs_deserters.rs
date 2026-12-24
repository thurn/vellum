// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeong Jeong's Deserters {1}{W}
//! Creature — Human Rebel Ally, 1/2
//!
//! When this creature enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 825e02d3df18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeongJeongsDeserters
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
