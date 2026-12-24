// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeska, Warrior Adept {2}{R}{R}
//! Legendary Creature — Human Barbarian Warrior, 3/1
//!
//! First strike, haste
//! {T}: Jeska deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 2b1af03217e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaWarriorAdept
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
