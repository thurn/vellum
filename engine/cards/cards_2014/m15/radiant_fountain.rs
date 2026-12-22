// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Fountain
//! Land
//!
//! When this land enters, you gain 2 life.
//! {T}: Add {C}.
// End of the generated card header.
// Phase draft 4a3788d38c77: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiantFountain
    .abilities(&[
        when_enters(&gain_life(you(), 2)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
