// Generated from the card store by `just card header`: notes go below the end marker.
//! Festering Gulch
//! Land — Desert
//!
//! This land enters tapped.
//! When this land enters, it deals 1 damage to target opponent.
//! {T}: Add {B} or {G}.
// End of the generated card header.
// Provisional (unread 0b6136f2d231, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FesteringGulch
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
    ])
    .card();
