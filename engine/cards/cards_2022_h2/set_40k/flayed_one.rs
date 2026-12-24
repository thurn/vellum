// Generated from the card store by `just card header`: notes go below the end marker.
//! Flayed One {2}{B}
//! Artifact Creature — Necron, 4/1
//!
//! Lifelink
//! Flesh Flayer — When this creature enters, mill three cards.
// End of the generated card header.
// Phase draft cbdc85e8b1e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlayedOne
    .keywords(Keywords::LIFELINK)
    .abilities(&[when_enters(&mill(you(), 3))])
    .flavor_words(&[FlavorWord::new(0, "Flesh Flayer")])
    .card();
