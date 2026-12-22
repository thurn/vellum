// Generated from the card store by `just card header`: notes go below the end marker.
//! Suburban Sanctuary
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {W}.
//! {4}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Phase draft e3c469ff5f51: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuburbanSanctuary
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&surveil(you(), 1)),
    ])
    .card();
