// Generated from the card store by `just card header`: notes go below the end marker.
//! Paradox Gardens
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {U}.
//! {2}{G}{U}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your
//! graveyard.)
// End of the generated card header.
// Phase draft 428c99a5dc66: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParadoxGardens
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{2}{G}{U}"), &[CostPart::TAP]))
            .effect(&surveil(you(), 1)),
    ])
    .card();
