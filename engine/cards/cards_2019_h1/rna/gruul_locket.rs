// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Locket {3}
//! Artifact
//!
//! {T}: Add {R} or {G}.
//! {R/G}{R/G}{R/G}{R/G}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (unread 81f96a3e3eb5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruulLocket
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{R/G}{R/G}{R/G}{R/G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
