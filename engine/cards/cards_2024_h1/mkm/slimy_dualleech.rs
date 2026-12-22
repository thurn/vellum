// Generated from the card store by `just card header`: notes go below the end marker.
//! Slimy Dualleech {3}{B}
//! Creature — Leech, 2/4
//!
//! At the beginning of combat on your turn, target creature you control with power 2 or less gets
//! +1/+0 and gains deathtouch until end of turn.
// End of the generated card header.
// Phase draft 42aac834de22: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlimyDualleech
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(2),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::DEATHTOUCH),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
