// Generated from the card store by `just card header`: notes go below the end marker.
//! Armageddon {3}{W}
//! Sorcery
//!
//! Destroy all lands.
// End of the generated card header.
// Provisional (unread 729d7d4d94ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Armageddon
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::LAND))))])
    .card();
