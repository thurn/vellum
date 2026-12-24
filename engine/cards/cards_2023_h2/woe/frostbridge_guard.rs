// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostbridge Guard {1}{W}
//! Creature — Elemental Soldier, 2/2
//!
//! {2}{W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 662e9c21ac13, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostbridgeGuard
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
