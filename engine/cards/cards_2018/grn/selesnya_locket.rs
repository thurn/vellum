// Generated from the card store by `just card header`: notes go below the end marker.
//! Selesnya Locket {3}
//! Artifact
//!
//! {T}: Add {G} or {W}.
//! {G/W}{G/W}{G/W}{G/W}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (unread f3dd6cb8eff2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelesnyaLocket
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{G/W}{G/W}{G/W}{G/W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
