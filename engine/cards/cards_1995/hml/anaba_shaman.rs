// Generated from the card store by `just card header`: notes go below the end marker.
//! Anaba Shaman {3}{R}
//! Creature — Minotaur Shaman, 2/2
//!
//! {R}, {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 0885bd0aeedc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnabaShaman
    .abilities(
        &[Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1))],
    )
    .card();
