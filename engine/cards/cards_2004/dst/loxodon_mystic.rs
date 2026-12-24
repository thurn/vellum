// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Mystic {3}{W}{W}
//! Creature — Elephant Cleric, 3/3
//!
//! {W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 2df79b963958, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonMystic
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
