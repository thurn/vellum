// Generated from the card store by `just card header`: notes go below the end marker.
//! Bristling Backwoods
//! Land — Desert
//!
//! This land enters tapped.
//! When this land enters, it deals 1 damage to target opponent.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Phase draft 688d46ba6764: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BristlingBackwoods
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 1)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();
