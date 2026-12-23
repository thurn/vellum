// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Banner {3}
//! Artifact
//!
//! {T}: Add {U}, {R}, or {W}.
//! {U}{R}{W}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft ef9815ea6258: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiBanner
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1011,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{U}{R}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
