// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Flare {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+0.
//! At the beginning of the upkeep of enchanted creature's controller, put a -0/-1 counter on that
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceFlare
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&add_counters(
            Objects::AttachedTo,
            CounterKind::MinusZeroMinusOne,
            1,
        )),
    ])
    .card();
