// Generated from the card store by `just card header`: notes go below the end marker.
//! Eland Umbra {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +0/+4.
//! Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and
//! destroy this Aura.)
// End of the generated card header.
// Provisional (unread ea170e51a9ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElandUmbra
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 4)],
        }),
        Ability::umbra_armor(),
    ])
    .card();
