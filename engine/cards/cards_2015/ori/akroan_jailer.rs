// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroan Jailer {W}
//! Creature — Human Soldier, 1/1
//!
//! {2}{W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 61cb86576f07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkroanJailer
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
