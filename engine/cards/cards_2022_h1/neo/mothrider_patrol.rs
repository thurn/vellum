// Generated from the card store by `just card header`: notes go below the end marker.
//! Mothrider Patrol {W}
//! Creature — Fox Warrior, 1/1
//!
//! Flying
//! {3}{W}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft fcf790827eaa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MothriderPatrol
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
