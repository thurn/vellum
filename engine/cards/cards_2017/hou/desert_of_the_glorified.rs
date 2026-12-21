// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert of the Glorified
//! Land — Desert
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! Cycling {1}{B} ({1}{B}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft f2af4f8a07f5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertOfTheGlorified
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::cycling(mana("{1}{B}")),
    ])
    .card();
