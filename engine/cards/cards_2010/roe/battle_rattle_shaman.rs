// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle-Rattle Shaman {3}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! At the beginning of combat on your turn, you may have target creature get +2/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleRattleShaman
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
            )),
    ])
    .card();
