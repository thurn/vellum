// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinding Drone {1}{U}
//! Creature — Eldrazi Drone, 1/3
//!
//! Devoid (This card has no color.)
//! {C}, {T}: Tap target creature. ({C} represents colorless mana.)
// End of the generated card header.
// Phase draft ec9b1920e8e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindingDrone
    .keywords(Keywords::DEVOID)
    .abilities(
        &[Ability::activated(Cost::of(mana("{C}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
