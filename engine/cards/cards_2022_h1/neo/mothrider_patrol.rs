// Generated from the card store by `just card header`: notes go below the end marker.
//! Mothrider Patrol {W}
//! Creature — Fox Warrior, 1/1
//!
//! Flying
//! {3}{W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread fcf790827eaa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MothriderPatrol
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
