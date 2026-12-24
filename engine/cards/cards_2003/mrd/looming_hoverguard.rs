// Generated from the card store by `just card header`: notes go below the end marker.
//! Looming Hoverguard {4}{U}{U}
//! Creature — Drone, 3/3
//!
//! Flying
//! When this creature enters, put target artifact on top of its owner's library.
// End of the generated card header.
// Provisional (unread c962a931e879, rulings, ui): `just set debt` says what is left to settle.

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
