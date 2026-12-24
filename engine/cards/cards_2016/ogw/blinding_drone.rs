// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinding Drone {1}{U}
//! Creature — Eldrazi Drone, 1/3
//!
//! Devoid (This card has no color.)
//! {C}, {T}: Tap target creature. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread ec9b1920e8e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindingDrone
    .keywords(Keywords::DEVOID)
    .abilities(
        &[Ability::activated(Cost::of(mana("{C}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
