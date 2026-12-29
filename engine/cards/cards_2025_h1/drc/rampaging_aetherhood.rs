// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Aetherhood {4}{G}
//! Creature — Snake Hydra, 4/4
//!
//! Trample, ward {2}
//! At the beginning of your upkeep, you get an amount of {E} (energy counters) equal to this
//! creature's power. Then you may pay one or more {E}. If you do, put that many +1/+1 counters on
//! this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampagingAetherhood
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            Effect::AddPlayerCounters {
                player: you(),
                kind: CounterKind::Energy,
                count: Amount::Power(this()),
            },
            may_pay_positive_counters(you(), CounterKind::Energy),
            if_then(
                if_you_do(),
                &Effect::AddCounters {
                    objects: this(),
                    kind: CounterKind::PlusOne,
                    count: Amount::ThatMany,
                },
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
