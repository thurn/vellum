// Generated from the card store by `just card header`: notes go below the end marker.
//! Witherbloom Campus
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {G}.
//! {4}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 12853f3cea76: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitherbloomCampus
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&scry(you(), 1)),
    ])
    .card();
