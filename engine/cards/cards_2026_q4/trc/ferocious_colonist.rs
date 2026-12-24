// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferocious Colonist {1}{R}
//! Creature — Klingon Citizen, 0/1
//!
//! Double strike
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
// End of the generated card header.
// Provisional (unread 3bc53d407bcc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerociousColonist
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::MELEE])
    .card();
