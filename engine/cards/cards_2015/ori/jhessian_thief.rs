// Generated from the card store by `just card header`: notes go below the end marker.
//! Jhessian Thief {2}{U}
//! Creature — Human Rogue, 1/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Phase draft e1c405836b52: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JhessianThief
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
