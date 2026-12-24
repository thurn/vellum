// Generated from the card store by `just card header`: notes go below the end marker.
//! Checkpoint Officer {1}{W}
//! Creature — Human Soldier, 1/2
//!
//! {1}{W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 9e59deb03de2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CheckpointOfficer
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
