// Generated from the card store by `just card header`: notes go below the end marker.
//! Fireslinger {1}{R}
//! Creature — Human Wizard, 1/1
//!
//! {T}: This creature deals 1 damage to any target and 1 damage to you.
// End of the generated card header.
// Provisional (unread 7788c0f85694, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fireslinger
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            deal_damage_to(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
