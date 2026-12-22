// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Geode {3}
//! Artifact
//!
//! When this artifact enters, scry 1.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft c1522a736d4d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaGeode
    .abilities(&[
        when_enters(&scry(you(), 1)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
