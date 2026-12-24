// Generated from the card store by `just card header`: notes go below the end marker.
//! Front Porch Sentries {1}{B}
//! Creature — Goblin Soldier, 2/2
//!
//! When this creature dies, target creature an opponent controls gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread ecc3af5fda5a, rulings, ui): `just set debt` says what is left to settle.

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
