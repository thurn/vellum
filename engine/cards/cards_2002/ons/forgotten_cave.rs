// Generated from the card store by `just card header`: notes go below the end marker.
//! Forgotten Cave
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! Cycling {R} ({R}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 3050f1f23884: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgottenCave
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::cycling(mana("{R}")),
    ])
    .card();
