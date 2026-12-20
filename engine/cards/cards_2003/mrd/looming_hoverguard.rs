// Generated from the card store by `just card header`: notes go below the end marker.
//! Looming Hoverguard {4}{U}{U}
//! Creature — Drone, 3/3
//!
//! Flying
//! When this creature enters, put target artifact on top of its owner's library.
// End of the generated card header.
// Phase draft c962a931e879: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoomingHoverguard
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
