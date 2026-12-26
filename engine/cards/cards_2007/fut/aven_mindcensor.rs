// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Mindcensor {2}{W}
//! Creature — Bird Wizard, 2/1
//!
//! Flash
//! Flying
//! If an opponent would search a library, that player searches the top four cards of that library
//! instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenMindcensor
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::replacing(&Replacement::searches_top(
        Players::EachOpponent,
        4,
    ))])
    .card();
