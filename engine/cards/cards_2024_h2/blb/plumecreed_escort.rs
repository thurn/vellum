// Generated from the card store by `just card header`: notes go below the end marker.
//! Plumecreed Escort {1}{U}
//! Creature — Bird Scout, 2/1
//!
//! Flash
//! Flying
//! When this creature enters, target creature you control gains hexproof until end of turn.
// End of the generated card header.
// Provisional (unread 907bc26d28db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlumecreedEscort
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        ))])
    .card();
