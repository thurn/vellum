// Generated from the card store by `just card header`: notes go below the end marker.
//! Oasis Gardener {3}
//! Artifact Creature — Scarecrow, 2/2
//!
//! When this creature enters, you gain 2 life.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 645bf87a6a79: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OasisGardener
    .abilities(&[
        when_enters(&gain_life(you(), 2)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
