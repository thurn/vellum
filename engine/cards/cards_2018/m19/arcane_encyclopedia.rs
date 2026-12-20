// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Encyclopedia {3}
//! Artifact — Book
//!
//! {3}, {T}: Draw a card.
// End of the generated card header.
// Phase draft 0e3a7bc4bc89: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneEncyclopedia
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&draw(you(), 1))
    ])
    .card();
