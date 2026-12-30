// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstable Mutation {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3.
//! At the beginning of the upkeep of enchanted creature's controller, put a -1/-1 counter on that
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnstableMutation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&add_counters(Objects::AttachedTo, CounterKind::MinusOne, 1)),
    ])
    .card();
