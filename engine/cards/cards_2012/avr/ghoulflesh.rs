// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghoulflesh {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -1/-1 and is a black Zombie in addition to its other colors and types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ghoulflesh
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(-1, -1),
                Modification::AddColors(Colors::BLACK),
                Modification::AddSubtype(Subtype::Zombie),
            ],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
