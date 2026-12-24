// Generated from the card store by `just card header`: notes go below the end marker.
//! Squall Drifter {1}{W}
//! Snow Creature — Elemental, 1/1
//!
//! Flying
//! {W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread b47664d8f2f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquallDrifter
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
