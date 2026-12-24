// Generated from the card store by `just card header`: notes go below the end marker.
//! Undersea Invader {4}{U}{U}
//! Creature — Giant Rogue, 5/6
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread 231ae5172199, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnderseaInvader
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
