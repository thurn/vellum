// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert of the Mindful
//! Land — Desert
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft af90368819e3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertOfTheMindful
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::cycling(mana("{1}{U}")),
    ])
    .card();
