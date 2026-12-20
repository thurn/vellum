// Generated from the card store by `just card header`: notes go below the end marker.
//! Acid Rain {3}{U}
//! Sorcery
//!
//! Destroy all Forests.
// End of the generated card header.
// Phase draft 04d204b817ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcidRain
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Forest))))])
    .card();
