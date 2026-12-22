// Generated from the card store by `just card header`: notes go below the end marker.
//! Fields of Strife
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {W}.
//! {2}{R}{W}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your
//! graveyard.)
// End of the generated card header.
// Phase draft c43d912d232e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieldsOfStrife
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{2}{R}{W}"), &[CostPart::TAP]))
            .effect(&surveil(you(), 1)),
    ])
    .card();
