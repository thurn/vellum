// Generated from the card store by `just card header`: notes go below the end marker.
//! Coastal Breach {6}{U}
//! Sorcery
//!
//! Undaunted (This spell costs {1} less to cast for each opponent.)
//! Return all nonland permanents to their owners' hands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoastalBreach
    .abilities(&[
        Ability::undaunted(),
        Ability::spell().effect(&return_to_hand(permanents(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))),
    ])
    .card();
