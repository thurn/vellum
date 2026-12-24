// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow-Covered Swamp
//! Basic Snow Land — Swamp
//!
//! ({T}: Add {B}.)
// End of the generated card header.
// Provisional (unread 5f6210ad47aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowCoveredSwamp
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card();
