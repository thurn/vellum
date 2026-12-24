// Generated from the card store by `just card header`: notes go below the end marker.
//! Their Name Is Death {3}{B}{B}{B}
//! Sorcery
//!
//! Destroy all nonartifact creatures.
// End of the generated card header.
// Provisional (unread dd484ef00d99, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheirNameIsDeath
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Types(Types::ARTIFACT)),
    ]))))])
    .card();
