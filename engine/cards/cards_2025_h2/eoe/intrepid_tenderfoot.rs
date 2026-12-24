// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrepid Tenderfoot {1}{G}
//! Creature — Insect Citizen, 2/2
//!
//! {3}: Put a +1/+1 counter on this creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 74e4c1cd4a0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntrepidTenderfoot
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .as_a_sorcery()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
