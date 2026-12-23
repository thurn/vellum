// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismite {2}
//! Artifact Creature — Golem, 2/1
//!
//! {2}: Add one mana of any color.
// End of the generated card header.
// Phase draft a130ab3da1b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Prismite
    .abilities(&[Ability::mana(
        Cost::mana(mana("{2}")),
        ManaSet::any_color(1),
    )])
    .card();
