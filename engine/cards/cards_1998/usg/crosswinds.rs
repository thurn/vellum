// Generated from the card store by `just card header`: notes go below the end marker.
//! Crosswinds {1}{G}
//! Enchantment
//!
//! Creatures with flying get -2/-0.
// End of the generated card header.
// Phase draft 18c67dfcc7d0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crosswinds
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(-2, 0)],
    })])
    .card();
