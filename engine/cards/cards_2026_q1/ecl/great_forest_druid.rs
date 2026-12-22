// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Forest Druid {1}{G}
//! Creature — Treefolk Druid, 0/4
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft c4fbe530ce12: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatForestDruid
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
