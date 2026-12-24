// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Banner {3}
//! Artifact
//!
//! {T}: Add {W}, {B}, or {G}.
//! {W}{B}{G}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 7f1d073cc070, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbzanBanner
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0101,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{W}{B}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
