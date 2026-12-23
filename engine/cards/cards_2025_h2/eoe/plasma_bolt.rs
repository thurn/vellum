// Generated from the card store by `just card header`: notes go below the end marker.
//! Plasma Bolt {R}
//! Sorcery
//!
//! Plasma Bolt deals 2 damage to any target.
//! Void — Plasma Bolt deals 3 damage instead if a nonland permanent left the battlefield this turn
//! or a spell was warped this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlasmaBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::VOID,
            &deal_damage_to_any_target(3),
            &deal_damage_to_any_target(2),
        ))])
    .card();
