// Generated from the card store by `just card header`: notes go below the end marker.
//! Azorius Locket {3}
//! Artifact
//!
//! {T}: Add {W} or {U}.
//! {W/U}{W/U}{W/U}{W/U}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (unread c3f4c29a4b32, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzoriusLocket
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{W/U}{W/U}{W/U}{W/U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
