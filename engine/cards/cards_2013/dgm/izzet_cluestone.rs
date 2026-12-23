// Generated from the card store by `just card header`: notes go below the end marker.
//! Izzet Cluestone {3}
//! Artifact
//!
//! {T}: Add {U} or {R}.
//! {U}{R}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 9ee0d1fcfabc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IzzetCluestone
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{U}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
