// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorn Thallid {1}{G}{G}
//! Creature — Fungus, 2/2
//!
//! At the beginning of your upkeep, put a spore counter on this creature.
//! Remove three spore counters from this creature: It deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 642e97768c50, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::ThornThallid
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Spore, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 3)]))
                .target(&TargetSpec::any_target())
                .effect(&deal_damage_to_any_target(1)),
        ])
        .card();
