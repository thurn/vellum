// Generated from the card store by `just card header`: notes go below the end marker.
//! Caustic Hound {5}{B}
//! Creature — Phyrexian Dog, 4/4
//!
//! When this creature dies, each player loses 4 life.
// End of the generated card header.
// Phase draft a4ec337a28dd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CausticHound
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&lose_life(each_player(), 4))])
    .card();
