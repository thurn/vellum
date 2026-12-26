// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Subdual {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets -2/-0 and loses all abilities. (Mutating onto the creature won't give it
//! new abilities. It can gain abilities in other ways.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticSubdual
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::ModifyPt(-2, 0),
            ],
        }),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
