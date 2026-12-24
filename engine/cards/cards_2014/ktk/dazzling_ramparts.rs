// Generated from the card store by `just card header`: notes go below the end marker.
//! Dazzling Ramparts {4}{W}
//! Creature — Wall, 0/7
//!
//! Defender
//! {1}{W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 17253d19e7da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DazzlingRamparts
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
