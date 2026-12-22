// Generated from the card store by `just card header`: notes go below the end marker.
//! Tranquil Thicket
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! Cycling {G} ({G}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft ece03dd96270: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranquilThicket
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::cycling(mana("{G}")),
    ])
    .card();
