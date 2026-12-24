// Generated from the card store by `just card header`: notes go below the end marker.
//! Electrostatic Infantry {1}{R}
//! Creature — Dwarf Wizard, 1/2
//!
//! Trample
//! Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread ababd6fe5949, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElectrostaticInfantry
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
