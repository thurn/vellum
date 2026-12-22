// Generated from the card store by `just card header`: notes go below the end marker.
//! Meditation Pools
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {U}.
//! {4}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Phase draft 8a79d5a0f7ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeditationPools
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
