// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruination {3}{R}
//! Sorcery
//!
//! Destroy all nonbasic lands.
// End of the generated card header.
// Provisional (unread 47d9ef971db2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ruination
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
    ]))))])
    .card();
