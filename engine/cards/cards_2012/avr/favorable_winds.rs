// Generated from the card store by `just card header`: notes go below the end marker.
//! Favorable Winds {1}{U}
//! Enchantment
//!
//! Creatures you control with flying get +1/+1.
// End of the generated card header.
// Provisional (unread 3fe6228242c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FavorableWinds
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Keywords(Keywords::FLYING),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
