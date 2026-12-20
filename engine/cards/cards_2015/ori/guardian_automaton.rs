// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian Automaton {4}
//! Artifact Creature — Construct, 3/3
//!
//! When this creature dies, you gain 3 life.
// End of the generated card header.
// Phase draft a8d75c00d146: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianAutomaton
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 3))])
    .card();
