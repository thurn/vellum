// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Funnel {1}{B}
//! Enchantment
//!
//! Noncreature spells you cast cost {2} less to cast.
//! Whenever you cast a noncreature spell, counter that spell unless you sacrifice a creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodFunnel
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Not(&Filter::Types(Types::CREATURE)),
            SpellCost::Less(2),
        )),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&unless(
            &counter(Objects::TriggeredOn),
            you(),
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
