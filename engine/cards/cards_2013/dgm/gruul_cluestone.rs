// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Cluestone {3}
//! Artifact
//!
//! {T}: Add {R} or {G}.
//! {R}{G}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread ef909d8f2457, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruulCluestone
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{R}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
