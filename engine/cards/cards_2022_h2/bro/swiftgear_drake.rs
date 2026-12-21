// Generated from the card store by `just card header`: notes go below the end marker.
//! Swiftgear Drake {5}
//! Artifact Creature — Drake, 2/4
//!
//! Flying, haste
//! When this creature enters, put up to one target card from a graveyard on the bottom of its
//! owner's library.
// End of the generated card header.
// Phase draft 66ae79310a16: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwiftgearDrake
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::Any,
        ))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
