// Generated from the card store by `just card header`: notes go below the end marker.
//! Guadosalam, Farplane Gateway
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {G} or {U}.
// End of the generated card header.
// Phase draft 17b1d41fc5db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuadosalamFarplaneGateway
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
    ])
    .card();
