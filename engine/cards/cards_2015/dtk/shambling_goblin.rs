// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambling Goblin {B}
//! Creature — Zombie Goblin, 1/1
//!
//! When this creature dies, target creature an opponent controls gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 33596f4f0369: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamblingGoblin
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
