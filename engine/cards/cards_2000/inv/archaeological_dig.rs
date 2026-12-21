// Generated from the card store by `just card header`: notes go below the end marker.
//! Archaeological Dig
//! Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice this land: Add one mana of any color.
// End of the generated card header.
// Phase draft d69e05efd69b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchaeologicalDig
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1)),
    ])
    .card();
