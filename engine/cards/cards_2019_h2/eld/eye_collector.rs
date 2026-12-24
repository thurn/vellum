// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye Collector {B}
//! Creature — Faerie, 1/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player, each player mills a card. (Each player
//! puts the top card of their library into their graveyard.)
// End of the generated card header.
// Provisional (unread 597c366d6ad5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeCollector
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&mill(each_player(), 1)),
    ])
    .card();
