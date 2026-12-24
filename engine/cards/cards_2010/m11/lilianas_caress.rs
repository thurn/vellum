// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Caress {1}{B}
//! Enchantment
//!
//! Whenever an opponent discards a card, that player loses 2 life.
// End of the generated card header.
// Provisional (unread 940ecfe5397f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianasCaress
    .abilities(&[Ability::triggered(&Trigger::discards(each_opponent()))
        .effect(&lose_life(that_player(), 2))])
    .card();
