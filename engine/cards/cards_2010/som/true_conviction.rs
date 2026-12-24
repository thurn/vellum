// Generated from the card store by `just card header`: notes go below the end marker.
//! True Conviction {3}{W}{W}{W}
//! Enchantment
//!
//! Creatures you control have double strike and lifelink.
// End of the generated card header.
// Provisional (unread a7ed68b67f8e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrueConviction
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(
            Keywords::DOUBLE_STRIKE.union(Keywords::LIFELINK),
        )],
    })])
    .card();
