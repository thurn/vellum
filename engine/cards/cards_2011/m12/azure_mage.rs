// Generated from the card store by `just card header`: notes go below the end marker.
//! Azure Mage {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! {3}{U}: Draw a card.
// End of the generated card header.
// Phase draft 32aeeb9ba837: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzureMage
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&draw(you(), 1))])
    .card();
