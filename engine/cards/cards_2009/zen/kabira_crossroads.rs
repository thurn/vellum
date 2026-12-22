// Generated from the card store by `just card header`: notes go below the end marker.
//! Kabira Crossroads
//! Land
//!
//! This land enters tapped.
//! When this land enters, you gain 2 life.
//! {T}: Add {W}.
// End of the generated card header.
// Phase draft 5acd95bcef5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KabiraCrossroads
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&gain_life(you(), 2)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    ])
    .card();
