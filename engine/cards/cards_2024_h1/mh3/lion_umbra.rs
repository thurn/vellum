// Generated from the card store by `just card header`: notes go below the end marker.
//! Lion Umbra {G}{G}
//! Enchantment — Aura
//!
//! Enchant modified creature (Equipment, Auras its controller controls, and counters are
//! modifications.)
//! Enchanted creature gets +3/+3 and has reach and vigilance.
//! Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and
//! destroy this Aura.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MODIFIED_CREATURE: Filter = Filter::All(&[creature(), Filter::Modified]);

pub static CARD: CardDef = Printed::LionUmbra
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(MODIFIED_CREATURE)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::REACH.union(Keywords::VIGILANCE)),
            ],
        }),
        Ability::umbra_armor(),
    ])
    .card();
