// Generated from the card store by `just card header`: notes go below the end marker.
//! Resolute Watchdog {W}
//! Creature — Dog, 1/3
//!
//! Defender
//! {1}, Sacrifice this creature: Target creature you control gains indestructible until end of
//! turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 64c8824627e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResoluteWatchdog
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
