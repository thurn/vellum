// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Fervor {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3 and has "At the beginning of your upkeep, put a -1/-1 counter on
//! this creature."
// End of the generated card header.
// Provisional (unread 90e6e9b0f3d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::ConsumingFervor
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(3, 3), Modification::grant(0)],
            }),
        ])
        .grants(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::MinusOne, 1)),
        ])
        .card();
