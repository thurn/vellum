// Generated from the card store by `just card header`: notes go below the end marker.
//! Lantern Spirit {2}{U}
//! Creature — Spirit, 2/1
//!
//! Flying
//! {U}: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread cdc55fb274bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LanternSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}"))).effect(&return_to_hand(this()))])
    .card();
