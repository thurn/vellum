// Generated from the card store by `just card header`: notes go below the end marker.
//! Lantern Spirit {2}{U}
//! Creature — Spirit, 2/1
//!
//! Flying
//! {U}: Return this creature to its owner's hand.
// End of the generated card header.
// Phase draft cdc55fb274bb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LanternSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}"))).effect(&return_to_hand(this()))])
    .card();
