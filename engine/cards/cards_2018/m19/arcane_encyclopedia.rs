// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Encyclopedia {3}
//! Artifact — Book
//!
//! {3}, {T}: Draw a card.
// End of the generated card header.
// Provisional (unread 0e3a7bc4bc89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneEncyclopedia
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&draw(you(), 1))
    ])
    .card();
