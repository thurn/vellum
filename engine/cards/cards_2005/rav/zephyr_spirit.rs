// Generated from the card store by `just card header`: notes go below the end marker.
//! Zephyr Spirit {5}{U}
//! Creature — Spirit, 0/6
//!
//! When this creature blocks, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread cedd3408dbf0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZephyrSpirit
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&return_to_hand(this()))])
    .card();
