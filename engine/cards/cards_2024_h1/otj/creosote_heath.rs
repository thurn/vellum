// Generated from the card store by `just card header`: notes go below the end marker.
//! Creosote Heath
//! Land — Desert
//!
//! This land enters tapped.
//! When this land enters, it deals 1 damage to target opponent.
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Provisional (unread 746eacf1ca6d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreosoteHeath
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
    ])
    .card();
