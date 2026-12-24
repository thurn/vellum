// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Sailor {U}
//! Creature — Spirit Pirate, 1/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying
//! {3}{U}: Draw a card.
// End of the generated card header.
// Provisional (unread 03dbb8b9a199, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralSailor
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&draw(you(), 1))])
    .card();
