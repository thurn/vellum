// Generated from the card store by `just card header`: notes go below the end marker.
//! Duty-Bound Dead {B}
//! Creature — Skeleton, 0/2
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! {3}{B}: Regenerate this creature. (The next time this creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread 930488584cd7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DutyBoundDead
    .abilities(&[
        Ability::exalted(),
        Ability::activated(Cost::mana(mana("{3}{B}"))).effect(&regenerate(this())),
    ])
    .card();
