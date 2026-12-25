// Generated from the card store by `just card header`: notes go below the end marker.
//! Trelasarra, Moon Dancer {G}{W}
//! Legendary Creature — Elf Cleric, 2/2
//!
//! Whenever you gain life, put a +1/+1 counter on Trelasarra and scry 1. (Look at the top card of
//! your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 0a748f6633c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrelasarraMoonDancer
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            scry(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
