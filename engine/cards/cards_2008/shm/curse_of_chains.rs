// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Chains {1}{W/U}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of each upkeep, tap enchanted creature.
// End of the generated card header.
// Phase draft eeee626439d0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfChains
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&Effect::Tap(Objects::AttachedTo)),
    ])
    .card();
