// Generated from the card store by `just card header`: notes go below the end marker.
//! Unholy Officiant {W}
//! Creature — Vampire Cleric, 1/2
//!
//! Vigilance
//! {4}{W}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 125167736d63, rulings, ui): `just set debt` says what is left to settle.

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
