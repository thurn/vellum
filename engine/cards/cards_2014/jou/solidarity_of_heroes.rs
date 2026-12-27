// Generated from the card store by `just card header`: notes go below the end marker.
//! Solidarity of Heroes {1}{G}
//! Instant
//!
//! Strive — This spell costs {1}{G} more to cast for each target beyond the first.
//! Choose any number of target creatures. Double the number of +1/+1 counters on each of them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolidarityOfHeroes
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{1}{G}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::creature().range(0, u8::MAX))
            .effect(&double_counters(target(), CounterKind::PlusOne)),
    ])
    .card();
