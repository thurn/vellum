// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Prayers {2}{G}{G}
//! Enchantment
//!
//! When this enchantment enters, you get {E}{E} (two energy counters).
//! You may cast creature spells with mana value 3 or less by paying {E} rather than paying their
//! mana costs. If you cast a spell this way, you may cast it as though it had flash.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalPrayers
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::rule_change(&RuleChange::cast_by_paying_counters_as_instant(
            Players::You,
            Filter::All(&[creature(), mana_value_at_most(3)]),
            &[CostPart::PayCounters(CounterKind::Energy, 1)],
        )),
    ])
    .card();
