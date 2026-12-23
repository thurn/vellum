// Generated from the card store by `just card header`: notes go below the end marker.
//! Prophetic Prism {2}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 1edfedb5c20b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PropheticPrism
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
