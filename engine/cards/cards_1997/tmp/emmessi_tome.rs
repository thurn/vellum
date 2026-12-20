// Generated from the card store by `just card header`: notes go below the end marker.
//! Emmessi Tome {4}
//! Artifact — Book
//!
//! {5}, {T}: Draw two cards, then discard a card.
// End of the generated card header.
// Phase draft 9404929f3fa8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmmessiTome
    .abilities(
        &[Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 2), discard(you(), 1)]))],
    )
    .card();
