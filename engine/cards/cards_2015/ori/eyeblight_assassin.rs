// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyeblight Assassin {2}{B}
//! Creature — Elf Assassin, 2/2
//!
//! When this creature enters, target creature an opponent controls gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread c6f1f1c5e947, rulings, ui): `just set debt` says what is left to settle.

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
