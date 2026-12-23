// Generated from the card store by `just card header`: notes go below the end marker.
//! Predatory Hunger {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever an opponent casts a creature spell, put a +1/+1 counter on enchanted creature.
// End of the generated card header.
// Phase draft ed02aa2362e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatoryHunger
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::casts(
            Players::EachOpponent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1)),
    ])
    .card();
