// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Golem {4}
//! Artifact Creature — Golem, 3/3
//!
//! At the beginning of your end step, this creature phases out. (While it's phased out, it's
//! treated as though it doesn't exist. It phases in before you untap during your next untap step.)
// End of the generated card header.
// Phase draft 7545a86cf743: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystalGolem
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&phase_out(this())),
    ])
    .card();
