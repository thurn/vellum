// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Empathy {1}{G}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, draw a card if you control a creature with the greatest power
//! among creatures on the battlefield. Otherwise, put a +1/+1 counter on a creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HAS_THE_GREATEST: Condition = exists(&permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::Stat {
        stat: Stat::Power,
        cmp: Comparison::AtLeast,
        value: StatValue::Amount(&Amount::Greatest(Stat::Power, &permanents(creature()))),
    },
])));

const UPKEEP: Trigger = Trigger::step(TurnStep::Upkeep, Players::You);

pub static CARD: CardDef = Printed::PrimalEmpathy
    .abilities(&[Ability::triggered(&UPKEEP).effect(&if_else(
        HAS_THE_GREATEST,
        &draw(you(), 1),
        &sequence(&[
            choose(
                you(),
                permanents(creature_you_control()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            add_counters(those(), CounterKind::PlusOne, 1),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
