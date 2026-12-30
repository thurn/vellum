// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Cadets {R}
//! Creature — Goblin, 2/1
//!
//! Whenever this creature blocks or becomes blocked, target opponent gains control of it. (This
//! removes this creature from combat.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinCadets
    .abilities(&[Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED)
        .target(&TargetSpec::opponent())
        .effect(&modify(
            this(),
            &[Modification::ControlBy(&target_player())],
            Duration::Indefinite,
        ))])
    .card();
