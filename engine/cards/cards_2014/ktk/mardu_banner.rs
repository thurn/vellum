// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Banner {3}
//! Artifact
//!
//! {T}: Add {R}, {W}, or {B}.
//! {R}{W}{B}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread f9fb83303142, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarduBanner
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1101,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{R}{W}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
