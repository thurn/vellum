// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Panoply {G}
//! Instant
//!
//! Strive — This spell costs {2}{G} more to cast for each target beyond the first.
//! Choose any number of target creatures. Put a +1/+1 counter on each of them.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesPanoply
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{2}{G}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::creature().range(0, u8::MAX))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
