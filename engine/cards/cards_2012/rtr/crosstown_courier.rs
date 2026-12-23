// Generated from the card store by `just card header`: notes go below the end marker.
//! Crosstown Courier {1}{U}
//! Creature — Vedalken, 2/1
//!
//! Whenever this creature deals combat damage to a player, that player mills that many cards.
// End of the generated card header.
// Phase draft 3998724818e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrosstownCourier
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Mill {
            player: that_player(),
            count: Amount::Carried,
        }),
    ])
    .card();
