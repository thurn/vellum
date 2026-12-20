// Generated from the card store by `just card header`: notes go below the end marker.
//! Unholy Officiant {W}
//! Creature — Vampire Cleric, 1/2
//!
//! Vigilance
//! {4}{W}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 125167736d63: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnholyOfficiant
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{W}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
