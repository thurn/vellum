// Generated from the card store by `just card header`: notes go below the end marker.
//! Flashfires {3}{R}
//! Sorcery
//!
//! Destroy all Plains.
// End of the generated card header.
// Provisional (unread 7048b26d14f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flashfires
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Plains))))])
    .card();
