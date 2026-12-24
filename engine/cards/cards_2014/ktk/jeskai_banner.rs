// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Banner {3}
//! Artifact
//!
//! {T}: Add {U}, {R}, or {W}.
//! {U}{R}{W}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread ef9815ea6258, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiBanner
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1011,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{U}{R}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
