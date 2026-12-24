// Generated from the card store by `just card header`: notes go below the end marker.
//! Falkenrath Perforator {1}{R}
//! Creature — Vampire, 2/1
//!
//! Whenever this creature attacks, it deals 1 damage to defending player.
// End of the generated card header.
// Provisional (unread 82cf7b8875f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalkenrathPerforator
    .abilities(&[whenever_attacks(&deal_damage_to(defending_player(), 1))])
    .card();
