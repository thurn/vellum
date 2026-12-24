// Generated from the card store by `just card header`: notes go below the end marker.
//! Safehold Elite {1}{G/W}
//! Creature — Elf Scout, 2/2
//!
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (unread 28651883e943, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SafeholdElite
    .abilities(&[Ability::persist()])
    .card();
