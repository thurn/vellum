// Generated from the card store by `just card header`: notes go below the end marker.
//! Timberland Ruins
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! {T}, Sacrifice this land: Add one mana of any color.
// End of the generated card header.
// Phase draft 70267f13a7a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimberlandRuins
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1)),
    ])
    .card();
