// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Skydiver {G}{U}
//! Creature — Merfolk Mutant, 1/1
//!
//! Flying
//! When this creature enters, put a +1/+1 counter on target creature you control.
//! {3}{G}{U}: Proliferate. (Choose any number of permanents and/or players, then give each another
//! counter of each kind already there.)
// End of the generated card header.
// Phase draft f30e358f0b78: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkSkydiver
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{3}{G}{U}"))).effect(&Effect::Proliferate),
    ])
    .card();
