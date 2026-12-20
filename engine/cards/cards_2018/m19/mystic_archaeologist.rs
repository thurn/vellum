// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Archaeologist {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! {3}{U}{U}: Draw two cards.
// End of the generated card header.
// Phase draft 2ae71f81fb17: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticArchaeologist
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}{U}"))).effect(&draw(you(), 2))])
    .card();
