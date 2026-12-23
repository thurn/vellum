// Generated from the card store by `just card header`: notes go below the end marker.
//! Saru, Unthreatened {2}{G}
//! Legendary Creature — Kelpien Officer, 3/2
//!
//! Flash
//! When Saru enters, another target creature you control gains hexproof until end of turn. (It
//! can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Phase draft cd5760eb6ca3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaruUnthreatened
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        ))])
    .card();
