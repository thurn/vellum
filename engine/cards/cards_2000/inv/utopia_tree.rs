// Generated from the card store by `just card header`: notes go below the end marker.
//! Utopia Tree {1}{G}
//! Creature — Plant, 0/2
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft e26901f718cc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UtopiaTree
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
