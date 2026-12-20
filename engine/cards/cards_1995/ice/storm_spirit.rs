// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Spirit {3}{G}{W}{U}
//! Creature — Elemental Spirit, 3/3
//!
//! Flying
//! {T}: This creature deals 2 damage to target creature.
// End of the generated card header.
// Phase draft 17c9d2db1ad8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();
