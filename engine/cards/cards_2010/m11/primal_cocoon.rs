// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Cocoon {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, put a +1/+1 counter on enchanted creature.
//! When enchanted creature attacks or blocks, sacrifice this Aura.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static BLOCKS: Trigger = Trigger::of(TriggerEvent::Blocks { what: None }, Subject::AttachedTo);

pub static CARD: CardDef =
    Printed::PrimalCocoon
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1)),
            Ability::triggered(
                &const { Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo).also(&BLOCKS) },
            )
            .effect(&sacrifice(this())),
        ])
        .card();
