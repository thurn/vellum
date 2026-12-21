// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra's Blessing {1}{W}
//! Enchantment
//!
//! Creatures you control have vigilance. (Attacking doesn't cause them to tap.)
// End of the generated card header.
// Phase draft 42be4404d486: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
