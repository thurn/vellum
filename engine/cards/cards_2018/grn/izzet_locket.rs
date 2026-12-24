// Generated from the card store by `just card header`: notes go below the end marker.
//! Izzet Locket {3}
//! Artifact
//!
//! {T}: Add {U} or {R}.
//! {U/R}{U/R}{U/R}{U/R}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (unread 276b4329547f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IzzetLocket
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{U/R}{U/R}{U/R}{U/R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
