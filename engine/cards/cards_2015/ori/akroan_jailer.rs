// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroan Jailer {W}
//! Creature — Human Soldier, 1/1
//!
//! {2}{W}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft 61cb86576f07: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkroanJailer
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
