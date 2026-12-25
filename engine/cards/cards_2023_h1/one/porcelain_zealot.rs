// Generated from the card store by `just card header`: notes go below the end marker.
//! Porcelain Zealot {3}{W}
//! Creature — Phyrexian Soldier, 2/3
//!
//! At the beginning of combat on your turn, target creature you control gets +1/+1 until end of
//! turn. If that creature has toxic, instead it gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PorcelainZealot
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&if_else(
                Condition::Is(target(), Filter::WithToxic),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
            )),
    ])
    .card();
