// Generated from the card store by `just card header`: notes go below the end marker.
//! Seedglaive Mentor {1}{R}{W}
//! Creature — Mouse Soldier, 3/2
//!
//! Vigilance, haste
//! Valiant — Whenever this creature becomes the target of a spell or ability you control for the
//! first time each turn, put a +1/+1 counter on it.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeedglaiveMentor
    .keywords(Keywords::HASTE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(
        &Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You),
    )
    .first_time_each_turn()
    .valiant()
    .effect(&add_counters(Objects::This, CounterKind::PlusOne, 1))])
    .card();
