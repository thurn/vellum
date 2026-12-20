// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Handservant {G}
//! Creature — Elf Warrior, 1/1
//!
//! Whenever a player casts a Giant spell, you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft fcda57617cd1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishHandservant
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Subtype(Subtype::Giant),
    ))
    .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();
