// Generated from the card store by `just card header`: notes go below the end marker.
//! Haradrim Spearmaster {2}{R}
//! Creature — Human Warrior, 2/3
//!
//! Reach
//! At the beginning of combat on your turn, another target creature you control gets +1/+0 until
//! end of turn.
// End of the generated card header.
// Phase draft 776d2e80f400: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaradrimSpearmaster
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
