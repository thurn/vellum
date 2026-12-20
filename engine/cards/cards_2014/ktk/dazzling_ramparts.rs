// Generated from the card store by `just card header`: notes go below the end marker.
//! Dazzling Ramparts {4}{W}
//! Creature — Wall, 0/7
//!
//! Defender
//! {1}{W}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft 17253d19e7da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DazzlingRamparts
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
