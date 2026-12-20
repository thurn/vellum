// Generated from the card store by `just card header`: notes go below the end marker.
//! Squall Drifter {1}{W}
//! Snow Creature — Elemental, 1/1
//!
//! Flying
//! {W}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft b47664d8f2f2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquallDrifter
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
