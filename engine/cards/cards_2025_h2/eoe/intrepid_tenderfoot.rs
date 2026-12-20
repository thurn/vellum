// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrepid Tenderfoot {1}{G}
//! Creature — Insect Citizen, 2/2
//!
//! {3}: Put a +1/+1 counter on this creature. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 74e4c1cd4a0c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntrepidTenderfoot
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .as_a_sorcery()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
