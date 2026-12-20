// Generated from the card store by `just card header`: notes go below the end marker.
//! Alesha's Legacy {1}{B}
//! Instant
//!
//! Target creature you control gains deathtouch and indestructible until end of turn. (Damage and
//! effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 4adcbcb58f06: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AleshasLegacy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
