// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Boost {2}{R}
//! Enchantment
//!
//! Creatures you control get +1/+0.
// End of the generated card header.
// Phase draft fbf00d0476cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerBoost
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
