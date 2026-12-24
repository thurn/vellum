// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Locket {3}
//! Artifact
//!
//! {T}: Add {U} or {B}.
//! {U/B}{U/B}{U/B}{U/B}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (unread 3ec4d8bac3e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirLocket
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{U/B}{U/B}{U/B}{U/B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
