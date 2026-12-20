// Generated from the card store by `just card header`: notes go below the end marker.
//! Book of Rass {6}
//! Artifact — Book
//!
//! {2}, Pay 2 life: Draw a card.
// End of the generated card header.
// Phase draft afe177686e92: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BookOfRass
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::Life(2)])).effect(&draw(you(), 1)),
    ])
    .card();
