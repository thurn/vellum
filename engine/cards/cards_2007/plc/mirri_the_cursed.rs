// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirri the Cursed {2}{B}{B}
//! Legendary Creature — Vampire Cat, 3/2
//!
//! Flying, first strike, haste
//! Whenever Mirri deals combat damage to a creature, put a +1/+1 counter on Mirri.
// End of the generated card header.
// Phase draft c7f455b76f20: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirriTheCursed
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::HASTE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
