// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Sailor {U}
//! Creature — Spirit Pirate, 1/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying
//! {3}{U}: Draw a card.
// End of the generated card header.
// Phase draft 03dbb8b9a199: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralSailor
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&draw(you(), 1))])
    .card();
