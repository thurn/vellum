// Generated from the card store by `just card header`: notes go below the end marker.
//! Jalum Tome {3}
//! Artifact — Book
//!
//! {2}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Phase draft b9506c45fee4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JalumTome
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))],
    )
    .card();
