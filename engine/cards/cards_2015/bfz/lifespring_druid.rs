// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifespring Druid {2}{G}
//! Creature — Elf Druid, 2/1
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 0e54f0103228: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifespringDruid
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
