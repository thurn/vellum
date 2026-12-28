// Generated from the card store by `just card header`: notes go below the end marker.
//! Speedball, New Warrior {2}{U/R}
//! Legendary Creature — Human Hero, 2/2
//!
//! Whenever a player casts a spell that targets Speedball, he gets +2/+2 until end of turn. You may
//! choose new targets for that spell.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpeedballNewWarrior
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, targets_this())).effect(&sequence(
            &[
                modify(
                    this(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
                Effect::OnStack(StackEffect::ChangeTargets {
                    of: Objects::TriggeredOn,
                    how: TargetChange::ChooseNew,
                }),
            ],
        )),
    ])
    .card();
