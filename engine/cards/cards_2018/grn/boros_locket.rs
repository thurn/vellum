// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Locket {3}
//! Artifact
//!
//! {T}: Add {R} or {W}.
//! {R/W}{R/W}{R/W}{R/W}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Phase draft 8cbb7a758b5a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosLocket
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{R/W}{R/W}{R/W}{R/W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
