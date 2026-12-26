// Generated from the card store by `just card header`: notes go below the end marker.
//! Vine Gecko {1}{G}
//! Creature — Elemental Lizard, 2/2
//!
//! The first kicked spell you cast each turn costs {1} less to cast.
//! Whenever you cast a kicked spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::VineGecko
        .abilities(&[
            Ability::rule_change(&RuleChange::nth_spell_costs(
                1,
                Players::You,
                Filter::WasKicked,
                SpellCost::Less(1),
            )),
            Ability::triggered(&Trigger::casts(Players::You, Filter::WasKicked))
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
