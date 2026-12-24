// Generated from the card store by `just card header`: notes go below the end marker.
//! Nebelgast Intruder {2}{U}
//! Creature — Spirit, 2/1
//!
//! Flash
//! Flying
//! When this creature enters, up to one target creature an opponent controls gets -2/-0 until end
//! of turn.
// End of the generated card header.
// Provisional (unread 51991c269971, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NebelgastIntruder
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
