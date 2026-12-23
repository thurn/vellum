// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter Soldier, Bucky Barnes {W}
//! Legendary Creature — Human Soldier Hero, 2/2
//!
//! Winter Soldier enters tapped.
// End of the generated card header.
// Phase draft efb2df4bc548: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WinterSoldierBuckyBarnes
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
