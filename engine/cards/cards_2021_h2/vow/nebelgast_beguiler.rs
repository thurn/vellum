// Generated from the card store by `just card header`: notes go below the end marker.
//! Nebelgast Beguiler {4}{W}
//! Creature — Spirit, 2/5
//!
//! {W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 60b7fabced25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NebelgastBeguiler
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
