// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Battle Priest {4}{W}
//! Creature — Elephant Cleric, 3/5
//!
//! At the beginning of combat on your turn, put a +1/+1 counter on another target creature you
//! control.
// End of the generated card header.
// Provisional (unread 69d905167aee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonBattlePriest
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
