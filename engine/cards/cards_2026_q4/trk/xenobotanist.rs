// Generated from the card store by `just card header`: notes go below the end marker.
//! Xenobotanist {1}{G}
//! Creature — Vulcan Scientist, 1/3
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft c805783e9709: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Xenobotanist
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
