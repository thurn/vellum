// Generated from the card store by `just card header`: notes go below the end marker.
//! Supply-Line Cranes {3}{W}{W}
//! Creature — Bird, 2/4
//!
//! Flying
//! When this creature enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft 22020b37267b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SupplyLineCranes
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
