// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Cluestone {3}
//! Artifact
//!
//! {T}: Add {U} or {B}.
//! {U}{B}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 3c863e8bce71, rulings, ui): `just set debt` says what is left to settle.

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
