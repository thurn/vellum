// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Rambler {5}{R}
//! Creature — Elemental, 6/4
//!
//! {2}{R}: This creature deals 1 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread e43d9680837e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicRambler
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}")))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(1))])
    .card();
