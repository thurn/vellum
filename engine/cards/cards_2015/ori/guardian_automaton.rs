// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian Automaton {4}
//! Artifact Creature — Construct, 3/3
//!
//! When this creature dies, you gain 3 life.
// End of the generated card header.
// Provisional (unread a8d75c00d146, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianAutomaton
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 3))])
    .card();
