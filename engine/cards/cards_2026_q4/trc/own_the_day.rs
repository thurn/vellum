// Generated from the card store by `just card header`: notes go below the end marker.
//! Own the Day {4}{R}{R}
//! Sorcery
//!
//! Battlefront — This spell costs {1} less to cast for each opponent you attacked this turn.
//! Untap all creatures that attacked this turn. After this main phase, there is an additional
//! combat phase followed by an additional main phase.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LESS_PER_OPPONENT: RuleChange = RuleChange::costs_less_for_each(&Amount::Tally(
    Players::You,
    Tally::OpponentsAttacked,
    Span::ThisTurn,
));

pub static CARD: CardDef = Printed::OwnTheDay
    .abilities(&[
        Ability::rule_change(&LESS_PER_OPPONENT).on_the_stack(),
        Ability::spell().effect(&sequence(&[
            Effect::Untap(permanents(Filter::All(&[
                creature(),
                Filter::AttackedThisTurn,
            ]))),
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Combat, TurnPhase::Main],
                only: None,
            }),
        ])),
    ])
    .card();
