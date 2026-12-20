// Generated from the card store by `just card header`: notes go below the end marker.
//! Henchbots {4}
//! Artifact Creature — Robot, 2/3
//!
//! When this creature enters, exile target tapped creature an opponent controls until this creature
//! leaves the battlefield.
// End of the generated card header.
// Phase draft 4eb3ff619f6b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Henchbots
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::Tapped,
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .card();
