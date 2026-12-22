// Generated from the card store by `just card header`: notes go below the end marker.
//! Torii Watchward {4}{W}
//! Creature — Spirit, 3/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft 553b7f8f7747: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToriiWatchward
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::soulshift(4)])
    .card();
