// Generated from the card store by `just card header`: notes go below the end marker.
//! Neurok Commando {1}{U}{U}
//! Creature — Human Rogue, 2/1
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! Whenever this creature deals combat damage to a player, you may draw a card.
// End of the generated card header.
// Provisional (unread 124fec4a4d00, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeurokCommando
    .keywords(Keywords::SHROUD)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
