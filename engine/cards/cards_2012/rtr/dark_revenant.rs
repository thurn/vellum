// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Revenant {3}{B}
//! Creature — Spirit, 2/2
//!
//! Flying
//! When this creature dies, put it on top of its owner's library.
// End of the generated card header.
// Provisional (unread 51c382526844, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkRevenant
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&put_into_library(
            that_card_from_your_graveyard(),
            LibraryPosition::Top,
        ))],
    )
    .card();
