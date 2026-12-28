// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Prototype {5}
//! Artifact Creature — Myr, 2/2
//!
//! At the beginning of your upkeep, put a +1/+1 counter on this creature.
//! This creature can't attack or block unless you pay {1} for each +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::MyrPrototype
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::CombatCostOnBy(
                    Objects::This,
                    &Amount::Counters(Objects::This, CounterKind::PlusOne),
                ),
                when: When::AsUsual,
            }),
        ])
        .card();
