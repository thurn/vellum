// Generated from the card store by `just card header`: notes go below the end marker.
//! Furious Reprisal {3}{R}
//! Sorcery
//!
//! Furious Reprisal deals 2 damage to each of two targets.
// End of the generated card header.
// Provisional (unread 12ad4ec54b73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuriousReprisal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(2, 2))
        .effect(&deal_damage_to_any_target(2))])
    .card();
