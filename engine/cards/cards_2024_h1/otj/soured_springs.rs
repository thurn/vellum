// Generated from the card store by `just card header`: notes go below the end marker.
//! Soured Springs
//! Land — Desert
//!
//! This land enters tapped.
//! When this land enters, it deals 1 damage to target opponent.
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Provisional (unread ab928f1196c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SouredSprings
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
    ])
    .card();
