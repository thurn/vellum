// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Trapper {1}{W}
//! Creature — Human Soldier, 1/2
//!
//! {W}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft 38f1f5b6334f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishTrapper
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
