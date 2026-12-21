// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert of the True
//! Land — Desert
//!
//! This land enters tapped.
//! {T}: Add {W}.
//! Cycling {1}{W} ({1}{W}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft da50f087bb34: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertOfTheTrue
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::cycling(mana("{1}{W}")),
    ])
    .card();
