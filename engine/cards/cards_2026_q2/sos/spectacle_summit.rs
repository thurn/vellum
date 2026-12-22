// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectacle Summit
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U} or {R}.
//! {2}{U}{R}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your
//! graveyard.)
// End of the generated card header.
// Phase draft 4a4b08b54ac0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectacleSummit
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{2}{U}{R}"), &[CostPart::TAP]))
            .effect(&surveil(you(), 1)),
    ])
    .card();
