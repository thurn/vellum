// Generated from the card store by `just card header`: notes go below the end marker.
//! Arwen Undómiel {G}{U}
//! Legendary Creature — Elf Noble, 2/2
//!
//! Whenever you scry, put a +1/+1 counter on target creature.
//! {4}{G}{U}: Scry 2.
// End of the generated card header.
// Phase draft e238189bb7da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArwenUndomiel
    .abilities(&[
        Ability::triggered(&Trigger::scries(Players::You))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{4}{G}{U}"))).effect(&scry(you(), 2)),
    ])
    .card();
