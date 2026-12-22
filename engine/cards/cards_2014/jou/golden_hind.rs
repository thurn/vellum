// Generated from the card store by `just card header`: notes go below the end marker.
//! Golden Hind {1}{G}
//! Creature — Elk, 2/1
//!
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft ed5b7dd2b4e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldenHind
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
