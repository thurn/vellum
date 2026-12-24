// Generated from the card store by `just card header`: notes go below the end marker.
//! Serene Heart {1}{G}
//! Instant
//!
//! Destroy all Auras.
// End of the generated card header.
// Provisional (unread c1eed79f6c21, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SereneHeart
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Aura))))])
    .card();
