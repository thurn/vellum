// Generated from the card store by `just card header`: notes go below the end marker.
//! Renet, Temporal Apprentice {3}{U}{U}
//! Legendary Creature — Human Wizard, 4/3
//!
//! Flash
//! When Renet enters, return each other nonland permanent that entered this turn to its owner's
//! hand.
// End of the generated card header.
// Provisional (unread 10bb0aba699b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenetTemporalApprentice
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&return_to_hand(Objects::Other(&permanents(
        Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            Filter::EnteredThisTurn,
        ]),
    ))))])
    .card();
