// Generated from the card store by `just card header`: notes go below the end marker.
//! Terror of the Peaks {3}{R}{R}
//! Creature — Dragon, 5/4
//!
//! Flying
//! Spells your opponents cast that target this creature cost an additional 3 life to cast.
//! Whenever another creature you control enters, this creature deals damage equal to that
//! creature's power to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TerrorOfThePeaks
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            targets_this(),
            SpellCost::Life(3),
        )),
        Ability::triggered(&ANOTHER_ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(vellum_card::SpecIx::new(0)),
                amount: Amount::Power(Objects::TriggeredOn),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
