// Generated from the card store by `just card header`: notes go below the end marker.
//! Splatter Goblin {1}{B}
//! Creature — Phyrexian Goblin, 2/1
//!
//! When this creature dies, target creature an opponent controls gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread d1467e45cd28, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplatterGoblin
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
