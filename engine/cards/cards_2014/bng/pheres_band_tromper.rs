// Generated from the card store by `just card header`: notes go below the end marker.
//! Pheres-Band Tromper {3}{G}
//! Creature — Centaur Warrior, 3/3
//!
//! Inspired — Whenever this creature becomes untapped, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread ff2df8a92bb5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PheresBandTromper
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
