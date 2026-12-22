// Generated from the card store by `just card header`: notes go below the end marker.
//! Gongaga, Reactor Town
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Phase draft f86d715fa26f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GongagaReactorTown
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();
