// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Cluestone {3}
//! Artifact
//!
//! {T}: Add {B} or {R}.
//! {B}{R}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 3f22a28abe03: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosCluestone
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{B}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
