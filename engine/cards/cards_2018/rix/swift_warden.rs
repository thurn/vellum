// Generated from the card store by `just card header`: notes go below the end marker.
//! Swift Warden {1}{G}{G}
//! Creature — Merfolk Warrior, 3/3
//!
//! Flash
//! When this creature enters, target Merfolk you control gains hexproof until end of turn. (It
//! can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Phase draft 311de212dd4d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwiftWarden
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Merfolk),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        ))])
    .card();
