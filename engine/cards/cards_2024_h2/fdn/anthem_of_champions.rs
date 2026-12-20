// Generated from the card store by `just card header`: notes go below the end marker.
//! Anthem of Champions {G}{W}
//! Enchantment
//!
//! Creatures you control get +1/+1.
// End of the generated card header.
// Phase draft 8f2153574af4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnthemOfChampions
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
