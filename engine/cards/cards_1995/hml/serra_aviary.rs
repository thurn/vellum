// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Aviary {3}{W}
//! World Enchantment
//!
//! Creatures with flying get +1/+1.
// End of the generated card header.
// Phase draft 2a325ebee6cc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerraAviary
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
