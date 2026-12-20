// Generated from the card store by `just card header`: notes go below the end marker.
//! Checkpoint Officer {1}{W}
//! Creature — Human Soldier, 1/2
//!
//! {1}{W}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft 9e59deb03de2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CheckpointOfficer
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
