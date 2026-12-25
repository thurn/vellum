// Generated from the card store by `just card header`: notes go below the end marker.
//! Samite Archer {1}{W}{U}
//! Creature — Human Cleric Archer, 1/1
//!
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn.
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 7f86b5eedbcf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SamiteArcher
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
