// Generated from the card store by `just card header`: notes go below the end marker.
//! Electrostatic Infantry {1}{R}
//! Creature — Dwarf Wizard, 1/2
//!
//! Trample
//! Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft ababd6fe5949: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElectrostaticInfantry
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
