// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Cluestone {3}
//! Artifact
//!
//! {T}: Add {G} or {U}.
//! {G}{U}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 6f5670a227b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicCluestone
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{G}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
