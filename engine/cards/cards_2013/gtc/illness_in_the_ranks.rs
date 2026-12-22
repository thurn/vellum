// Generated from the card store by `just card header`: notes go below the end marker.
//! Illness in the Ranks {B}
//! Enchantment
//!
//! Creature tokens get -1/-1.
// End of the generated card header.
// Phase draft a05a2ed2413a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
