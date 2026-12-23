// Generated from the card store by `just card header`: notes go below the end marker.
//! The Earth Crystal {2}{G}{G}
//! Legendary Artifact
//!
//! Green spells you cast cost {1} less to cast.
//! If one or more +1/+1 counters would be put on a creature you control, twice that many +1/+1
//! counters are put on that creature instead.
//! {4}{G}{G}, {T}: Distribute two +1/+1 counters among one or two target creatures you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheEarthCrystal
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Colors(Colors::GREEN),
            SpellCost::Less(1),
        )),
        Ability::replacing(&Replacement::counters_put(
            &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Multiply(2),
        )),
        Ability::activated(Cost::of(mana("{4}{G}{G}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .range(1, 2),
            )
            .effect(&distribute_counters(CounterKind::PlusOne, 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
