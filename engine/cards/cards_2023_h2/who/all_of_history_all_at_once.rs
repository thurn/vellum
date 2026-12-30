// Generated from the card store by `just card header`: notes go below the end marker.
//! All of History, All at Once {2}{U}{U}
//! Sorcery
//!
//! Time travel. (For each suspended card you own and each permanent you control with a time counter
//! on it, you may add or remove a time counter.)
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AllOfHistoryAllAtOnce
    .abilities(&[Ability::spell().effect(&time_travel()), Ability::storm()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HISTORY: &str = Card::AllOfHistoryAllAtOnce;
    const BEARER: &str = Prop::Vanilla;
    const ROCK: &str = Prop::Artifact;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The storm copy and the spell each time travel")
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .permanents(P0, &[Permanent::new(BEARER).counters(CounterKind::Time, 2)])
                .hand(P0, &[ROCK, HISTORY])
                .actions(&[
                    ME.casts(ROCK),
                    Resolve,
                    ME.casts(HISTORY),
                    Resolve,
                    stack(2),
                    Resolve,
                    ME.picks_up_to(BEARER),
                    ME.answers(DecisionKind::YesNo, Pick::Yes),
                    ME.counters(BEARER, CounterKind::Time, 3),
                    Resolve,
                    ME.picks_up_to(BEARER),
                    ME.answers(DecisionKind::YesNo, Pick::Yes),
                    ME.counters(BEARER, CounterKind::Time, 4),
                ]),
        ];
}
