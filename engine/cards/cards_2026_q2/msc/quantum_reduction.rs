// Generated from the card store by `just card header`: notes go below the end marker.
//! Quantum Reduction {1}{U}
//! Enchantment — Aura
//!
//! Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 2 or more.)
//! You may cast this spell as though it had flash if it's cast using teamwork.
//! Enchant creature
//! Enchanted creature gets -5/-0 and loses all abilities.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuantumReduction
    .casting(&[CastingOption::TeamworkFlash(2)])
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::ModifyPt(-5, 0),
            ],
        }),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
