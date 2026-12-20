// Generated from the card store by `just card header`: notes go below the end marker.
//! Meteor Golem {7}
//! Artifact Creature — Golem, 3/3
//!
//! When this creature enters, destroy target nonland permanent an opponent controls.
// End of the generated card header.
// Phase draft 18eea90006ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeteorGolem
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
