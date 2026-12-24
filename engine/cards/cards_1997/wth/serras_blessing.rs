// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra's Blessing {1}{W}
//! Enchantment
//!
//! Creatures you control have vigilance. (Attacking doesn't cause them to tap.)
// End of the generated card header.
// Provisional (unread 42be4404d486, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerrasBlessing
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
