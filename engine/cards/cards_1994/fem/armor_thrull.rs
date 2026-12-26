// Generated from the card store by `just card header`: notes go below the end marker.
//! Armor Thrull {2}{B}
//! Creature — Thrull, 1/3
//!
//! {T}, Sacrifice this creature: Put a +1/+2 counter on target creature.
// End of the generated card header.
// Provisional (unread 0cbf572a97c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmorThrull
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOnePlusTwo, 1))])
    .card();
