// Generated from the card store by `just card header`: notes go below the end marker.
//! Panic {R}
//! Instant
//!
//! Cast this spell only during combat before blockers are declared.
//! Target creature can't block this turn.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Panic
    .cast_only_if(&Condition::Any(&[
        during(None, TurnPoint::Step(TurnStep::BeginningOfCombat)),
        during(None, TurnPoint::Step(TurnStep::DeclareAttackers)),
    ]))
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
