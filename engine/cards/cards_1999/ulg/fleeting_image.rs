// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleeting Image {2}{U}
//! Creature — Illusion, 2/1
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! {1}{U}: Return this creature to its owner's hand.
// End of the generated card header.
// Phase draft 6c4a6e383f78: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetingImage
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&return_to_hand(this()))])
    .card();
