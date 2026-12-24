// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Locket {3}
//! Artifact
//!
//! {T}: Add {B} or {G}.
//! {B/G}{B/G}{B/G}{B/G}, {T}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (unread 790e3ea784ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariLocket
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{B/G}{B/G}{B/G}{B/G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
