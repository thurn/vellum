// Generated from the card store by `just card header`: notes go below the end marker.
//! Tsunami {3}{G}
//! Sorcery
//!
//! Destroy all Islands.
// End of the generated card header.
// Provisional (unread 4a313e3f238d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tsunami
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Island))))])
    .card();
