// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyeblight Assassin {2}{B}
//! Creature — Elf Assassin, 2/2
//!
//! When this creature enters, target creature an opponent controls gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft c6f1f1c5e947: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeblightAssassin
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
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
