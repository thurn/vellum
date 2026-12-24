// Generated from the card store by `just card header`: notes go below the end marker.
//! Torii Watchward {4}{W}
//! Creature — Spirit, 3/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 553b7f8f7747, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToriiWatchward
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::soulshift(4)])
    .card();
