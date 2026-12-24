// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Skydiver {G}{U}
//! Creature — Merfolk Mutant, 1/1
//!
//! Flying
//! When this creature enters, put a +1/+1 counter on target creature you control.
//! {3}{G}{U}: Proliferate. (Choose any number of permanents and/or players, then give each another
//! counter of each kind already there.)
// End of the generated card header.
// Provisional (unread f30e358f0b78, rulings, ui): `just set debt` says what is left to settle.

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
