// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravaged Highlands
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! {T}, Sacrifice this land: Add one mana of any color.
// End of the generated card header.
// Phase draft 97fc04c170cd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavagedHighlands
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1)),
    ])
    .card();
