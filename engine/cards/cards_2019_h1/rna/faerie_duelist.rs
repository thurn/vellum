// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Duelist {1}{U}
//! Creature — Faerie Rogue, 1/2
//!
//! Flash
//! Flying
//! When this creature enters, target creature an opponent controls gets -2/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 3a28e240de7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieDuelist
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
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
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
