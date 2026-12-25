// Generated from the card store by `just card header`: notes go below the end marker.
//! Hydra's Growth {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, put a +1/+1 counter on enchanted creature.
//! At the beginning of your upkeep, double the number of +1/+1 counters on enchanted creature.
// End of the generated card header.
// Provisional (unread f904e06a5500, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HydrasGrowth
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&double_counters(Objects::AttachedTo, CounterKind::PlusOne)),
    ])
    .card();
