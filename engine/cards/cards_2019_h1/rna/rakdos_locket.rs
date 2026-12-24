// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Locket {3}
//! Artifact
//!
//! {T}: Add {B} or {R}.
//! {B/R}{B/R}{B/R}{B/R}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (unread 929f7c2fc68a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosLocket
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{B/R}{B/R}{B/R}{B/R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
