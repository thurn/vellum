// Generated from the card store by `just card header`: notes go below the end marker.
//! Citadel Castellan {1}{G}{W}
//! Creature — Human Knight, 2/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Renown 2 (When this creature deals combat damage to a player, if it isn't renowned, put two
//! +1/+1 counters on it and it becomes renowned.)
// End of the generated card header.
// Provisional (unread 2732bba2cd12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitadelCastellan
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::renown(2)])
    .card();
