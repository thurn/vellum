// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravages of War {3}{W}
//! Sorcery
//!
//! Destroy all lands.
// End of the generated card header.
// Provisional (unread 6b9f22902e74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavagesOfWar
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::LAND))))])
    .card();
