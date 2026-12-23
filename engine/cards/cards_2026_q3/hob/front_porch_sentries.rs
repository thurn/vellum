// Generated from the card store by `just card header`: notes go below the end marker.
//! Front Porch Sentries {1}{B}
//! Creature — Goblin Soldier, 2/2
//!
//! When this creature dies, target creature an opponent controls gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft ecc3af5fda5a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontPorchSentries
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
