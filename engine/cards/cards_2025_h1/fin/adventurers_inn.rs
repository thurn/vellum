// Generated from the card store by `just card header`: notes go below the end marker.
//! Adventurer's Inn
//! Land — Town
//!
//! When this land enters, you gain 2 life.
//! {T}: Add {C}.
// End of the generated card header.
// Phase draft 83b36f99a011: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdventurersInn
    .abilities(&[
        when_enters(&gain_life(you(), 2)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
