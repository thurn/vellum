// Generated from the card store by `just card header`: notes go below the end marker.
//! Serene Heart {1}{G}
//! Instant
//!
//! Destroy all Auras.
// End of the generated card header.
// Phase draft c1eed79f6c21: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SereneHeart
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Aura))))])
    .card();
