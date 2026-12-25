// Generated from the card store by `just card header`: notes go below the end marker.
//! Weldfast Engineer {1}{B}{R}
//! Creature — Human Artificer, 3/3
//!
//! At the beginning of combat on your turn, target artifact creature you control gets +2/+0 until
//! end of turn.
// End of the generated card header.
// Provisional (unread 34382b03c1b8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeldfastEngineer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
