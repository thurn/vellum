// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow-Covered Wastes
//! Basic Snow Land
//!
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (unread fcacf95dd430, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowCoveredWastes
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();
