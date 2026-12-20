// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Arrester {W}
//! Creature — Human Soldier, 0/3
//!
//! {1}{U}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft 69974335a8a1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EliteArrester
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
