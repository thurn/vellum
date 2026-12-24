// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Blessing {3}{G}{G}{W}
//! Enchantment
//!
//! Creatures you control get +3/+3.
// End of the generated card header.
// Provisional (unread badbf00fc832, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectiveBlessing
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(3, 3)],
    })])
    .card();
