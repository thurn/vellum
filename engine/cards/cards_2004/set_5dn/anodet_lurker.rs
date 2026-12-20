// Generated from the card store by `just card header`: notes go below the end marker.
//! Anodet Lurker {5}
//! Artifact Creature — Construct, 3/3
//!
//! When this creature dies, you gain 3 life.
// End of the generated card header.
// Phase draft 4733453f0bc8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnodetLurker
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 3))])
    .card();
