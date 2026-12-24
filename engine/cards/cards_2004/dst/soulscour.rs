// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulscour {7}{W}{W}{W}
//! Sorcery
//!
//! Destroy all nonartifact permanents.
// End of the generated card header.
// Provisional (unread d2c039d87cd0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Soulscour
    .abilities(&[
        Ability::spell().effect(&destroy(permanents(Filter::Not(&Filter::Types(
            Types::ARTIFACT,
        ))))),
    ])
    .card();
