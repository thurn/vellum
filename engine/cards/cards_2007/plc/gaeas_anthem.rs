// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Anthem {1}{G}{G}
//! Enchantment
//!
//! Creatures you control get +1/+1.
// End of the generated card header.
// Phase draft b9e53bedfc6f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasAnthem
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
