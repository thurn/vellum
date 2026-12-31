// Generated from the card store by `just card header`: notes go below the end marker.
//! Purging Scythe {5}
//! Artifact
//!
//! At the beginning of your upkeep, this artifact deals 2 damage to the creature with the least
//! toughness. If two or more creatures are tied for least toughness, you choose one of them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEAST: Filter = Filter::All(&[
    creature(),
    Filter::stat(
        Stat::Toughness,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Least(Stat::Toughness, &permanents(creature()))),
    ),
]);

pub static CARD: CardDef = Printed::PurgingScythe
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose(
                you(),
                permanents(LEAST),
                Prompt::new(Purpose::Choose).most(1),
            ),
            Effect::DealDamage {
                to: Recipients::Permanents(those()),
                amount: Amount::Fixed(2),
            },
        ])),
    ])
    .card();
