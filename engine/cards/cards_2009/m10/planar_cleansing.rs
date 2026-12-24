// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Cleansing {3}{W}{W}{W}
//! Sorcery
//!
//! Destroy all nonland permanents.
// End of the generated card header.
// Provisional (unread 59459bcb3f05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarCleansing
    .abilities(&[
        Ability::spell().effect(&destroy(permanents(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))),
    ])
    .card();
