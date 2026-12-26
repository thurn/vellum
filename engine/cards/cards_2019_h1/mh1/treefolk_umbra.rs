// Generated from the card store by `just card header`: notes go below the end marker.
//! Treefolk Umbra {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +0/+2 and assigns combat damage equal to its toughness rather than its
//! power.
//! Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and
//! destroy this Aura.)
// End of the generated card header.
// Provisional (unread 65498fff84c1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreefolkUmbra
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
        Ability::rule_change(&assigns_combat_damage(
            Objects::AttachedTo,
            Assigns::Toughness,
        ))
        .in_paragraph_before(),
        Ability::umbra_armor(),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::And]),
        Wording::of(2).joined(&[Join::And]),
    ])
    .card();
