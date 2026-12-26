// Generated from the card store by `just card header`: notes go below the end marker.
//! Metamorphic Alteration {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! As this Aura enters, choose a creature.
//! Enchanted creature is a copy of the chosen creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetamorphicAlteration
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::choose_permanent_as_enters(&creature())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::CopyEntryChoice],
        }),
    ])
    .card();
