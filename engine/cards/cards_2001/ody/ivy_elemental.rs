// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivy Elemental {X}{G}
//! Creature — Elemental, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 9af5ededd7b1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IvyElemental
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::X,
    ))])
    .card();
