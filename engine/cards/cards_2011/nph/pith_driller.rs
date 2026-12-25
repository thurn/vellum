// Generated from the card store by `just card header`: notes go below the end marker.
//! Pith Driller {4}{B/P}
//! Artifact Creature — Phyrexian Horror, 2/4
//!
//! ({B/P} can be paid with either {B} or 2 life.)
//! When this creature enters, put a -1/-1 counter on target creature.
// End of the generated card header.
// Provisional (unread 5f62c2f14a7a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PithDriller
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::MinusOne, 1))])
    .card();
