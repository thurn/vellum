// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostbridge Guard {1}{W}
//! Creature — Elemental Soldier, 2/2
//!
//! {2}{W}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft 662e9c21ac13: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostbridgeGuard
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
