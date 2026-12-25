// Generated from the card store by `just card header`: notes go below the end marker.
//! Mammoth Umbra {4}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3 and has vigilance.
//! Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and
//! destroy this Aura.)
// End of the generated card header.
// Provisional (unread ebd1c98b465c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MammothUmbra
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::umbra_armor(),
    ])
    .card();
