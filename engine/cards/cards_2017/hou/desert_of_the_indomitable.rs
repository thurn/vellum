// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert of the Indomitable
//! Land — Desert
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! Cycling {1}{G} ({1}{G}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft be8fb64da3e7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertOfTheIndomitable
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::cycling(mana("{1}{G}")),
    ])
    .card();
