// Generated from the card store by `just card header`: notes go below the end marker.
//! Tamiyo's Safekeeping {G}
//! Instant
//!
//! Target permanent you control gains hexproof and indestructible until end of turn. You gain 2
//! life. (A permanent with hexproof and indestructible can't be the target of spells or abilities
//! your opponents control. Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 5120dcc9035d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TamiyosSafekeeping
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Whose(&Players::You),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 2),
        ]))])
    .card();
