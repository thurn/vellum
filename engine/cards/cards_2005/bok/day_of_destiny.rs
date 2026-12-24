// Generated from the card store by `just card header`: notes go below the end marker.
//! Day of Destiny {3}{W}
//! Legendary Enchantment
//!
//! Legendary creatures you control get +2/+2.
// End of the generated card header.
// Provisional (unread 4f6357c4b452, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DayOfDestiny
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
