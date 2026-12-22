// Generated from the card store by `just card header`: notes go below the end marker.
//! Quandrix Campus
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {U}.
//! {4}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 6efcf7737de0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuandrixCampus
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&scry(you(), 1)),
    ])
    .card();
