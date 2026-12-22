// Generated from the card store by `just card header`: notes go below the end marker.
//! Seafloor Debris
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! {T}, Sacrifice this land: Add one mana of any color.
// End of the generated card header.
// Phase draft b46ed4901b77: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeafloorDebris
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1)),
    ])
    .card();
