// Generated from the card store by `just card header`: notes go below the end marker.
//! Futurist Forge {1}{U}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {3}{U}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (unread 58571d87c44a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuturistForge
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::SACRIFICE]))
            .effect(&draw(you(), 2)),
    ])
    .card();
