// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Convergence {2}{W}{W}
//! Enchantment
//!
//! This enchantment enters with seven omen counters on it.
//! At the beginning of your upkeep, remove an omen counter from this enchantment. If there are no
//! omen counters on this enchantment, the player with the highest life total wins the game. If two
//! or more players are tied for highest life total, the game is a draw.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_OMENS: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Omen),
    Comparison::Equal,
    Amount::Fixed(0),
);

const TIED: Condition = Condition::Compare(
    Amount::PlayerCount(Players::MostLife),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::CelestialConvergence
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Omen,
            &Amount::Fixed(7),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            remove_counters(this(), CounterKind::Omen, 1),
            if_then(
                NO_OMENS,
                &if_else(TIED, &draw_game(), &win_game(Players::MostLife)),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_scenario_types::{Assertion, Ending};

    const CONVERGENCE: &str = Card::CelestialConvergence;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("with the last omen counter gone, the most life wins")
            .at(2, P1, TurnStep::End)
            .permanents(
                P0,
                &[Permanent::new(CONVERGENCE).counters(CounterKind::Omen, 1)],
            )
            .life(P1, 10)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                Action::assert(Assertion::Outcome {
                    outcome: Ending::Win { player: P0 },
                }),
            ]),
        Scenario::new("a tie for the most life is a draw")
            .at(2, P1, TurnStep::End)
            .permanents(
                P0,
                &[Permanent::new(CONVERGENCE).counters(CounterKind::Omen, 1)],
            )
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                Action::assert(Assertion::Outcome {
                    outcome: Ending::Draw,
                }),
            ]),
        Scenario::new("with a counter left the game goes on")
            .at(2, P1, TurnStep::End)
            .permanents(
                P0,
                &[Permanent::new(CONVERGENCE).counters(CounterKind::Omen, 2)],
            )
            .life(P1, 10)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                Action::assert(Assertion::Outcome {
                    outcome: Ending::InProgress,
                }),
            ]),
    ];
}
