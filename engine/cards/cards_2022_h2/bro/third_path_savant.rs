// Generated from the card store by `just card header`: notes go below the end marker.
//! Third Path Savant {2}{U}
//! Creature — Human Wizard, 2/3
//!
//! {7}: Draw two cards.
// End of the generated card header.
// Phase draft 1cbf6a3cc7b3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThirdPathSavant
    .abilities(&[Ability::activated(Cost::mana(mana("{7}"))).effect(&draw(you(), 2))])
    .card();
