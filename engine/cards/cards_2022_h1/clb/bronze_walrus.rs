// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronze Walrus {3}
//! Artifact Creature — Walrus, 2/2
//!
//! When this creature enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft e081c37b1627: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BronzeWalrus
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
