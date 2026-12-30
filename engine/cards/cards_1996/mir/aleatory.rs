// Generated from the card store by `just card header`: notes go below the end marker.
//! Aleatory {1}{R}
//! Instant
//!
//! Cast this spell only during combat after blockers are declared.
//! Flip a coin. If you win the flip, target creature gets +1/+1 until end of turn.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aleatory
    .cast_only_if(&Condition::Any(&[
        during(None, TurnPoint::Step(TurnStep::DeclareBlockers)),
        during(None, TurnPoint::Step(TurnStep::FirstStrikeDamage)),
        during(None, TurnPoint::Step(TurnStep::CombatDamage)),
        during(None, TurnPoint::Step(TurnStep::EndOfCombat)),
    ]))
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                flip_coin(you()),
                if_then(
                    if_you_win_the_flip(),
                    &modify(
                        target(),
                        &[Modification::ModifyPt(1, 1)],
                        Duration::EndOfTurn,
                    ),
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop])])
    .card();
