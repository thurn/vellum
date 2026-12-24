// Generated from the card store by `just card header`: notes go below the end marker.
//! High-Speed Hoverbike {2}
//! Artifact — Vehicle, 2/2
//!
//! Flash
//! Flying
//! When this Vehicle enters, tap up to one target creature.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft cea87fe0b61d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighSpeedHoverbike
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::Tap(target())),
        Ability::crew(1),
    ])
    .card();
