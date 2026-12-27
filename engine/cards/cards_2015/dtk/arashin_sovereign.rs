// Generated from the card store by `just card header`: notes go below the end marker.
//! Arashin Sovereign {5}{G}{W}
//! Creature — Dragon, 6/6
//!
//! Flying
//! When this creature dies, you may put it on your choice of the top or bottom of its owner's
//! library.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The player who controlled it as it died chooses, not its owner, and may leave it in the
/// graveyard. A card that has left that graveyard is a new object, which nothing moves.
pub static CARD: CardDef = Printed::ArashinSovereign
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(
        you(),
        &one_of(&[
            put_into_library(
                Objects::TriggeredOnIn(Zone::Graveyard),
                LibraryPosition::Top,
            ),
            put_into_library(
                Objects::TriggeredOnIn(Zone::Graveyard),
                LibraryPosition::Bottom,
            ),
        ]),
    ))])
    .card();
