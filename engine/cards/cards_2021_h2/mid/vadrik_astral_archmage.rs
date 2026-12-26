// Generated from the card store by `just card header`: notes go below the end marker.
//! Vadrik, Astral Archmage {1}{U}{R}
//! Legendary Creature — Human Wizard, 1/2
//!
//! If it's neither day nor night, it becomes day as Vadrik enters.
//! Instant and sorcery spells you cast cost {X} less to cast, where X is Vadrik's power.
//! Whenever day becomes night or night becomes day, put a +1/+1 counter on Vadrik.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VadrikAstralArchmage
    .abilities(&[
        Ability::replacing(&Replacement::BECOMES_DAY_AS_ENTERS),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            SpellCost::LessBy(&Amount::Power(Objects::This)),
        ))
        .where_x(),
        Ability::triggered(&Trigger::DAY_NIGHT_CHANGES).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
