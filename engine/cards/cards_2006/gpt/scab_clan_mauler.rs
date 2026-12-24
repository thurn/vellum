// Generated from the card store by `just card header`: notes go below the end marker.
//! Scab-Clan Mauler {R}{G}
//! Creature — Human Berserker, 1/1
//!
//! Bloodthirst 2 (If an opponent was dealt damage this turn, this creature enters with two +1/+1
//! counters on it.)
//! Trample
// End of the generated card header.
// Provisional (unread 632447b18a72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScabClanMauler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::bloodthirst(2)])
    .card();
