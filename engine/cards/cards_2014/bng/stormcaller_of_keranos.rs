// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormcaller of Keranos {2}{R}
//! Creature — Human Shaman, 2/2
//!
//! Haste
//! {1}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 870274a5de47: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormcallerOfKeranos
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&scry(you(), 1))])
    .card();
