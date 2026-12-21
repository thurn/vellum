// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepwood Tantiv {4}{G}
//! Creature — Beast, 2/4
//!
//! Whenever this creature becomes blocked, you gain 2 life.
// End of the generated card header.
// Phase draft ef2e918ab565: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepwoodTantiv
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&gain_life(you(), 2))])
    .card();
