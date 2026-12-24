// Generated from the card store by `just card header`: notes go below the end marker.
//! Nine-Tail White Fox {2}{U}
//! Creature — Fox Spirit, 2/2
//!
//! Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 3eff5aa546fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NineTailWhiteFox
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
