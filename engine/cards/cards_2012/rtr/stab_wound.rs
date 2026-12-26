// Generated from the card store by `just card header`: notes go below the end marker.
//! Stab Wound {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -2/-2.
//! At the beginning of the upkeep of enchanted creature's controller, that player loses 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StabWound
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-2, -2)],
        }),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&lose_life(that_player(), 2)),
    ])
    .card();
