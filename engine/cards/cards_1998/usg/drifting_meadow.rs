// Generated from the card store by `just card header`: notes go below the end marker.
//! Drifting Meadow
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft b09c37c0262a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DriftingMeadow
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::cycling(mana("{2}")),
    ])
    .card();
