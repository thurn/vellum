// Generated from the card store by `just card header`: notes go below the end marker.
//! Biting Tether {4}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! You control enchanted creature.
//! At the beginning of your upkeep, put a -1/-1 counter on enchanted creature.
// End of the generated card header.
// Provisional (unread 41249b1f5e83, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::BitingTether
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::Control],
            }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(Objects::AttachedTo, CounterKind::MinusOne, 1)),
        ])
        .card();
