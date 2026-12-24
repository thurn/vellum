// Generated from the card store by `just card header`: notes go below the end marker.
//! Skinrender {2}{B}{B}
//! Creature — Phyrexian Zombie, 3/3
//!
//! When this creature enters, put three -1/-1 counters on target creature.
// End of the generated card header.
// Provisional (unread c9ec28304f08, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skinrender
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::MinusOne, 3))])
    .card();
