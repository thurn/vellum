// Generated from the card store by `just card header`: notes go below the end marker.
//! Tsunami {3}{G}
//! Sorcery
//!
//! Destroy all Islands.
// End of the generated card header.
// Phase draft 4a313e3f238d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tsunami
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Island))))])
    .card();
