// Generated from the card store by `just card header`: notes go below the end marker.
//! Drake Umbra {4}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3 and has flying.
//! Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and
//! destroy this Aura.)
// End of the generated card header.
// Provisional (unread 0104fa2967f3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrakeUmbra
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::umbra_armor(),
    ])
    .card();
