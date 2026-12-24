// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Chains {1}{W/U}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of each upkeep, tap enchanted creature.
// End of the generated card header.
// Provisional (unread eeee626439d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfChains
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&Effect::Tap(Objects::AttachedTo)),
    ])
    .card();
