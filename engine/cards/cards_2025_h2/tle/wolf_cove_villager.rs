// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolf Cove Villager {W}
//! Creature — Human Peasant, 2/2
//!
//! This creature enters tapped.
// End of the generated card header.
// Phase draft ae013c528576: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WolfCoveVillager
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
