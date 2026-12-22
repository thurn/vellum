// Generated from the card store by `just card header`: notes go below the end marker.
//! Momentum {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, you may put a growth counter on this Aura.
//! Enchanted creature gets +1/+1 for each growth counter on this Aura.
// End of the generated card header.
// Phase draft 6023a19c7500: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Momentum
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Growth, 1))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Growth),
                &Amount::Counters(Objects::This, CounterKind::Growth),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
