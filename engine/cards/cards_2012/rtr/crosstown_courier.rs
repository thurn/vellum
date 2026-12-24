// Generated from the card store by `just card header`: notes go below the end marker.
//! Crosstown Courier {1}{U}
//! Creature — Vedalken, 2/1
//!
//! Whenever this creature deals combat damage to a player, that player mills that many cards.
// End of the generated card header.
// Provisional (unread 3998724818e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrosstownCourier
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Mill {
            player: that_player(),
            count: Amount::Carried,
        }),
    ])
    .card();
