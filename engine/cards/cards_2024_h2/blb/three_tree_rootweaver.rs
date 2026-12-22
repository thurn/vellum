// Generated from the card store by `just card header`: notes go below the end marker.
//! Three Tree Rootweaver {1}{G}
//! Creature — Mole Druid, 1/3
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 9cc8efe55c6a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreeTreeRootweaver
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
