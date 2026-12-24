// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravnica at War {3}{W}
//! Sorcery
//!
//! Exile all multicolored permanents.
// End of the generated card header.
// Provisional (unread 5dd027074f58, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavnicaAtWar
    .abilities(&[Ability::spell().effect(&exile(permanents(Filter::Multicolored)))])
    .card();
