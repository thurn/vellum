// Generated from the card store by `just card header`: notes go below the end marker.
//! Wayward Soul {2}{U}{U}
//! Creature — Spirit, 3/2
//!
//! Flying
//! {U}: Put this creature on top of its owner's library.
// End of the generated card header.
// Provisional (unread e24b08e642c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaywardSoul
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .effect(&put_into_library(this(), LibraryPosition::Top))])
    .card();
