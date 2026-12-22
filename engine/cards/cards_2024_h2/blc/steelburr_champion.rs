// Generated from the card store by `just card header`: notes go below the end marker.
//! Steelburr Champion {2}{W}
//! Creature — Mouse Soldier, 1/1
//!
//! Offspring {1}{W} (You may pay an additional {1}{W} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! Vigilance
//! Whenever an opponent casts a noncreature spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 29604a4cb09b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelburrChampion
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&Trigger::casts(Players::EachOpponent, noncreature()))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .casting(&[CastingOption::Offspring(mana("{1}{W}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
