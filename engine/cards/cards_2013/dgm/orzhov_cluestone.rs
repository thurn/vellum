// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhov Cluestone {3}
//! Artifact
//!
//! {T}: Add {W} or {B}.
//! {W}{B}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 61eb414d025e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrzhovCluestone
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{W}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
