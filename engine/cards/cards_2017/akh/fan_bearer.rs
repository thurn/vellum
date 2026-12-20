// Generated from the card store by `just card header`: notes go below the end marker.
//! Fan Bearer {W}
//! Creature — Zombie, 1/2
//!
//! {2}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft 8c3730a90ff8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FanBearer
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
