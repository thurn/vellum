// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Golem {4}
//! Artifact Creature — Golem, 3/3
//!
//! At the beginning of your end step, this creature phases out. (While it's phased out, it's
//! treated as though it doesn't exist. It phases in before you untap during your next untap step.)
// End of the generated card header.
// Provisional (unread 7545a86cf743, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystalGolem
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&phase_out(this())),
    ])
    .card();
