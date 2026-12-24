// Generated from the card store by `just card header`: notes go below the end marker.
//! Boiling Seas {3}{R}
//! Sorcery
//!
//! Destroy all Islands.
// End of the generated card header.
// Provisional (unread 7de614b5bbfb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoilingSeas
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Island))))])
    .card();
