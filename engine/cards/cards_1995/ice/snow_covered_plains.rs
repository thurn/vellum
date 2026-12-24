// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow-Covered Plains
//! Basic Snow Land — Plains
//!
//! ({T}: Add {W}.)
// End of the generated card header.
// Provisional (unread 47a2f57f8dbf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowCoveredPlains
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])
    .card();
