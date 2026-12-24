// Generated from the card store by `just card header`: notes go below the end marker.
//! Scaldkin {3}{U}
//! Creature — Elemental, 2/2
//!
//! Flying
//! {2}{R}, Sacrifice this creature: It deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread c1fd23123875, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scaldkin
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
