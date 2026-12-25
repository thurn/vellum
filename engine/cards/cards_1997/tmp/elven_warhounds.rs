// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Warhounds {3}{G}
//! Creature — Dog, 2/2
//!
//! Whenever this creature becomes blocked by a creature, put that creature on top of its owner's
//! library.
// End of the generated card header.
// Provisional (unread 0f957a06f7b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvenWarhounds
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&put_into_library(that_card(), LibraryPosition::Top))])
    .card();
