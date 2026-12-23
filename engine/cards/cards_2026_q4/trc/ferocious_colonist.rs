// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferocious Colonist {1}{R}
//! Creature — Klingon Citizen, 0/1
//!
//! Double strike
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
// End of the generated card header.
// Phase draft 3bc53d407bcc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerociousColonist
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::MELEE])
    .card();
