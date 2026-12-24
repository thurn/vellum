// Generated from the card store by `just card header`: notes go below the end marker.
//! Fate Unraveler {3}{B}
//! Enchantment Creature — Hag, 3/4
//!
//! Whenever an opponent draws a card, this creature deals 1 damage to that player.
// End of the generated card header.
// Provisional (unread 33fc6aebdcc6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FateUnraveler
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::EachOpponent) })
            .effect(&deal_damage_to(that_player(), 1)),
    ])
    .card();
