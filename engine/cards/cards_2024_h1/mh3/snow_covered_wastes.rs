// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow-Covered Wastes
//! Basic Snow Land
//!
//! {T}: Add {C}.
// End of the generated card header.
// Phase draft fcacf95dd430: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowCoveredWastes
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();
