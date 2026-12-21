// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparring Mummy {3}{W}
//! Creature — Zombie, 3/3
//!
//! When this creature enters, untap target creature.
// End of the generated card header.
// Phase draft da101779f648: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparringMummy
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&Effect::Untap(target()))])
    .card();
