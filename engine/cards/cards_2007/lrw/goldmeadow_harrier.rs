// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldmeadow Harrier {W}
//! Creature — Kithkin Soldier, 1/1
//!
//! {W}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft 255120632a51: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldmeadowHarrier
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
