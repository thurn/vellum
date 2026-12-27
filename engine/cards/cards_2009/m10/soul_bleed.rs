// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Bleed {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of the upkeep of enchanted creature's controller, that player loses 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulBleed
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::ControllerOf(Objects::AttachedTo),
        ))
        .effect(&lose_life(that_player(), 1)),
    ])
    .card();
