// Generated from the card store by `just card header`: notes go below the end marker.
//! Anarchy {2}{R}{R}
//! Sorcery
//!
//! Destroy all white permanents.
// End of the generated card header.
// Provisional (unread b9be4fdb9b23, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Anarchy
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Colors(Colors::WHITE))))])
    .card();
