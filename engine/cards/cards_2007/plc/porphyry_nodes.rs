// Generated from the card store by `just card header`: notes go below the end marker.
//! Porphyry Nodes {W}
//! Enchantment
//!
//! At the beginning of your upkeep, destroy the creature with the least power. It can't be
//! regenerated. If two or more creatures are tied for least power, you choose one of them.
//! When there are no creatures on the battlefield, sacrifice this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEAST: Filter = Filter::All(&[
    creature(),
    Filter::stat(
        Stat::Power,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Least(Stat::Power, &permanents(creature()))),
    ),
]);

pub static CARD: CardDef = Printed::PorphyryNodes
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose(
                you(),
                permanents(LEAST),
                Prompt::new(Purpose::Choose).most(1),
            ),
            destroy_without_regeneration(those()),
        ])),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(creature())),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
