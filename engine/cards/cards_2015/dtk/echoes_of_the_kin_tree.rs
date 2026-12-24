// Generated from the card store by `just card header`: notes go below the end marker.
//! Echoes of the Kin Tree {1}{W}
//! Enchantment
//!
//! {2}{W}: Bolster 1. (Choose a creature with the least toughness among creatures you control and
//! put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread df9e32d657e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoesOfTheKinTree
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&bolster(1))])
    .card();
