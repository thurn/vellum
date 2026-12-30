// Generated from the card store by `just card header`: notes go below the end marker.
//! Dralnu's Crusade {1}{B}{R}
//! Enchantment
//!
//! All Goblins get +1/+1.
//! All Goblins are black and are Zombies in addition to their other creature types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GOBLINS: Objects = permanents(Filter::Subtype(Subtype::Goblin));

pub static CARD: CardDef = Printed::DralnusCrusade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: GOBLINS,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: GOBLINS,
            condition: None,
            modifications: &[
                Modification::SetColors(Colors::BLACK),
                Modification::AddSubtype(Subtype::Zombie),
            ],
        }),
    ])
    .card();
