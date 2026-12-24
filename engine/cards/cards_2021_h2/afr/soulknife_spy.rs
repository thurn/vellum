// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulknife Spy {2}{U}
//! Creature — Elf Rogue, 3/2
//!
//! Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 94a31ed79492, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulknifeSpy
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
