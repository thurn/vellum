// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Artillery {1}{R}{R}
//! Creature — Goblin Warrior, 1/3
//!
//! {T}: This creature deals 2 damage to any target and 3 damage to you.
// End of the generated card header.
// Provisional (unread f3e508ea13f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinArtillery
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            deal_damage_to(you(), 3),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
