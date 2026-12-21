// Generated from the card store by `just card header`: notes go below the end marker.
//! Titania's Chosen {2}{G}
//! Creature — Elf Archer, 1/1
//!
//! Whenever a player casts a green spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 06889a7c7487: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitaniasChosen
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Colors(Colors::GREEN),
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
