// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleeting Image {2}{U}
//! Creature — Illusion, 2/1
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! {1}{U}: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 6c4a6e383f78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetingImage
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&return_to_hand(this()))])
    .card();
