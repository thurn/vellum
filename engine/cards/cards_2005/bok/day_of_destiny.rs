// Generated from the card store by `just card header`: notes go below the end marker.
//! Day of Destiny {3}{W}
//! Legendary Enchantment
//!
//! Legendary creatures you control get +2/+2.
// End of the generated card header.
// Phase draft 4f6357c4b452: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
