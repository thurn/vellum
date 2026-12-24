// Generated from the card store by `just card header`: notes go below the end marker.
//! Illness in the Ranks {B}
//! Enchantment
//!
//! Creature tokens get -1/-1.
// End of the generated card header.
// Provisional (unread a05a2ed2413a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllnessInTheRanks
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Token,
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(-1, -1)],
    })])
    .card();
