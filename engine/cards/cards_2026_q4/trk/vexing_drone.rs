// Generated from the card store by `just card header`: notes go below the end marker.
//! Vexing Drone {1}{W}
//! Artifact Creature — Borg, 2/2
//!
//! When this creature enters, tap target creature an opponent controls.
// End of the generated card header.
// Phase draft 9a804f21aac5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VexingDrone
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
