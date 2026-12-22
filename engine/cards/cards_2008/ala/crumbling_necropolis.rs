// Generated from the card store by `just card header`: notes go below the end marker.
//! Crumbling Necropolis
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}, {B}, or {R}.
// End of the generated card header.
// Phase draft d33f7c1b2239: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrumblingNecropolis
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1110,
            amount: 1,
        }),
    ])
    .card();
