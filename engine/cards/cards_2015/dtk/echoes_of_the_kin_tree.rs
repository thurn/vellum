// Generated from the card store by `just card header`: notes go below the end marker.
//! Echoes of the Kin Tree {1}{W}
//! Enchantment
//!
//! {2}{W}: Bolster 1. (Choose a creature with the least toughness among creatures you control and
//! put a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft df9e32d657e3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoesOfTheKinTree
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&bolster(1))])
    .card();
