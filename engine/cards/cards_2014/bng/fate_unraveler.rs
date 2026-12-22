// Generated from the card store by `just card header`: notes go below the end marker.
//! Fate Unraveler {3}{B}
//! Enchantment Creature — Hag, 3/4
//!
//! Whenever an opponent draws a card, this creature deals 1 damage to that player.
// End of the generated card header.
// Phase draft 33fc6aebdcc6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FateUnraveler
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::EachOpponent) })
            .effect(&deal_damage_to(that_player(), 1)),
    ])
    .card();
