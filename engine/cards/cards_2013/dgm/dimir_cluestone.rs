// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Cluestone {3}
//! Artifact
//!
//! {T}: Add {U} or {B}.
//! {U}{B}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 3c863e8bce71: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirCluestone
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{U}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
