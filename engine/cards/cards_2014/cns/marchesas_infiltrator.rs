// Generated from the card store by `just card header`: notes go below the end marker.
//! Marchesa's Infiltrator {2}{U}
//! Creature — Human Rogue, 1/1
//!
//! Dethrone (Whenever this creature attacks the player with the most life or tied for most life,
//! put a +1/+1 counter on it.)
//! Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread ea53106eaefd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchesasInfiltrator
    .abilities(&[
        Ability::DETHRONE,
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
