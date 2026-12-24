// Generated from the card store by `just card header`: notes go below the end marker.
//! Hundred-Talon Kami {4}{W}
//! Creature — Spirit, 2/3
//!
//! Flying
//! Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 703a6554e5ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HundredTalonKami
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::soulshift(4)])
    .card();
