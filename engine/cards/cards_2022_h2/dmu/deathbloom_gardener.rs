// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathbloom Gardener {2}{G}
//! Creature — Elf Druid, 1/1
//!
//! Deathtouch
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft b7df4c7ccf9a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathbloomGardener
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
