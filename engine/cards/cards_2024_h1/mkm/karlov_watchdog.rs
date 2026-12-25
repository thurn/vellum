// Generated from the card store by `just card header`: notes go below the end marker.
//! Karlov Watchdog {3}{W}
//! Creature — Dog, 3/2
//!
//! Vigilance
//! Permanents your opponents control can't be turned face up during your turn.
//! Whenever you attack with three or more creatures, creatures you control get +1/+1 until end of
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Permanents your opponents control can't be turned face up".
static KEPT_DOWN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TurnFaceUp(permanents(Filter::Whose(&Players::EachOpponent))),
    when: When::Never,
};

pub static CARD: CardDef = Printed::KarlovWatchdog
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&KEPT_DOWN).only_if(&Condition::TurnOf(Players::You)),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::at_least(3),
        ))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
