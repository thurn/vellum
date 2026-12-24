// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Arrester {W}
//! Creature — Human Soldier, 0/3
//!
//! {1}{U}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 69974335a8a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EliteArrester
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
