// Generated from the card store by `just card header`: notes go below the end marker.
//! Draco {16}
//! Artifact Creature — Dragon, 9/9
//!
//! Domain — This spell costs {2} less to cast for each basic land type among lands you control.
//! Flying
//! Domain — At the beginning of your upkeep, sacrifice this creature unless you pay {10}. This cost
//! is reduced by {2} for each basic land type among lands you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
]));

const DOMAIN: Amount = Amount::Distinct(Quality::BasicLandType, &LANDS);

pub static CARD: CardDef = Printed::Draco
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Times(2, &DOMAIN)),
        ))
        .on_the_stack()
        .domain(),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .domain()
            .effect(&unless(
                &sacrifice(this()),
                you(),
                Cost::part(&CostPart::GenericFor(&Amount::Difference(
                    &Amount::Fixed(10),
                    &Amount::Times(2, &DOMAIN),
                ))),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
