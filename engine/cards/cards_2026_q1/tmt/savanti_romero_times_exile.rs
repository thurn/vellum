// Generated from the card store by `just card header`: notes go below the end marker.
//! Savanti Romero, Time's Exile {3}{B}{B}
//! Legendary Creature — Demon Wizard, 4/4
//!
//! Trample
//! At the beginning of combat on your turn, put a +1/+1 counter on Savanti Romero. Then you draw X
//! cards and lose X life, where X is the number of counters on Savanti Romero.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavantiRomeroTimesExile
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                with_saved_count(
                    &Amount::AllCounters(&Objects::This),
                    &sequence(&[
                        Effect::Draw {
                            player: you(),
                            count: Amount::Carried,
                        },
                        Effect::LoseLife {
                            player: you(),
                            amount: Amount::Carried,
                        },
                    ]),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
