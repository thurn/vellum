// Generated from the card store by `just card header`: notes go below the end marker.
//! University Campus
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {U}.
//! {4}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Phase draft 6e96d1503fb2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UniversityCampus
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&surveil(you(), 1)),
    ])
    .card();
