// Generated from the card store by `just card header`: notes go below the end marker.
//! Chance-Met Elves {2}{G}
//! Creature — Elf Warrior, 3/2
//!
//! Whenever you scry, put a +1/+1 counter on this creature. This ability triggers only once each
//! turn.
// End of the generated card header.
// Phase draft fe7ea0a5b007: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChanceMetElves
    .abilities(&[Ability::triggered(&Trigger::scries(Players::You))
        .triggers_once_each_turn()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
