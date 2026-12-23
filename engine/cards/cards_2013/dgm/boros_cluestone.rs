// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Cluestone {3}
//! Artifact
//!
//! {T}: Add {R} or {W}.
//! {R}{W}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 66fc12978770: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosCluestone
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{R}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
