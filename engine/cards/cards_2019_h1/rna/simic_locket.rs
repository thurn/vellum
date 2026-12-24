// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Locket {3}
//! Artifact
//!
//! {T}: Add {G} or {U}.
//! {G/U}{G/U}{G/U}{G/U}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (unread ccbac6e799cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicLocket
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{G/U}{G/U}{G/U}{G/U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
