// Generated from the card store by `just card header`: notes go below the end marker.
//! Acid Rain {3}{U}
//! Sorcery
//!
//! Destroy all Forests.
// End of the generated card header.
// Provisional (unread 04d204b817ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcidRain
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Forest))))])
    .card();
