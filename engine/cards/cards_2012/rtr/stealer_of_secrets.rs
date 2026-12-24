// Generated from the card store by `just card header`: notes go below the end marker.
//! Stealer of Secrets {2}{U}
//! Creature — Human Rogue, 2/2
//!
//! Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread b37ead5589a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StealerOfSecrets
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
