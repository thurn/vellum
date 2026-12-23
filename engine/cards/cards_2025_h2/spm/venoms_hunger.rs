// Generated from the card store by `just card header`: notes go below the end marker.
//! Venom's Hunger {4}{B}
//! Sorcery
//!
//! This spell costs {2} less to cast if you control a Villain.
//! Destroy target creature. You gain 2 life.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomsHunger
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&exists(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Villain),
            Filter::Whose(&Players::You),
        ])))),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[destroy(target()), gain_life(you(), 2)])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
