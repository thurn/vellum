// Generated from the card store by `just card header`: notes go below the end marker.
//! Archivist {2}{U}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Draw a card.
// End of the generated card header.
// Phase draft e279fd854f27: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Archivist
    .abilities(&[Ability::activated(Cost::TAP).effect(&draw(you(), 1))])
    .card();
