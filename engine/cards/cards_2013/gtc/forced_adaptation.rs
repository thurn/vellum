// Generated from the card store by `just card header`: notes go below the end marker.
//! Forced Adaptation {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, put a +1/+1 counter on enchanted creature.
// End of the generated card header.
// Phase draft 932c6a0c6094: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::ForcedAdaptation
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1)),
        ])
        .card();
