// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeping Corrosion {2}{G}{G}
//! Sorcery
//!
//! Destroy all artifacts.
// End of the generated card header.
// Provisional (unread 9c3015c4136b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreepingCorrosion
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ARTIFACT))))])
    .card();
