// Generated from the card store by `just card header`: notes go below the end marker.
//! Memorial to Genius
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! {4}{U}, {T}, Sacrifice this land: Draw two cards.
// End of the generated card header.
// Phase draft d38a29b1f339: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemorialToGenius
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::of(
            mana("{4}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
