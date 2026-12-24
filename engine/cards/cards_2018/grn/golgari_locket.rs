// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Locket {3}
//! Artifact
//!
//! {T}: Add {B} or {G}.
//! {B/G}{B/G}{B/G}{B/G}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Phase draft 790e3ea784ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariLocket
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{B/G}{B/G}{B/G}{B/G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
