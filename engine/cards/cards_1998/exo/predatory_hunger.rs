// Generated from the card store by `just card header`: notes go below the end marker.
//! Predatory Hunger {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever an opponent casts a creature spell, put a +1/+1 counter on enchanted creature.
// End of the generated card header.
// Provisional (unread ed02aa2362e4, rulings, ui): `just set debt` says what is left to settle.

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
