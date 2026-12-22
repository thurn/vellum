// Generated from the card store by `just card header`: notes go below the end marker.
//! Riven Turnbull {5}{U}{B}
//! Legendary Creature — Human Advisor, 5/7
//!
//! {T}: Add {B}.
// End of the generated card header.
// Phase draft 1ad2d835ec29: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RivenTurnbull
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card();
