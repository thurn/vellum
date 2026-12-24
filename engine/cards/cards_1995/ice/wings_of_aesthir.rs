// Generated from the card store by `just card header`: notes go below the end marker.
//! Wings of Aesthir {W}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+0 and has flying and first strike.
// End of the generated card header.
// Provisional (unread e00457956ac0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingsOfAesthir
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)),
            ],
        }),
    ])
    .card();
