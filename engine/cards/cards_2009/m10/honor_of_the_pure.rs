// Generated from the card store by `just card header`: notes go below the end marker.
//! Honor of the Pure {1}{W}
//! Enchantment
//!
//! White creatures you control get +1/+1.
// End of the generated card header.
// Phase draft 1edfa49dec99: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HonorOfThePure
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::WHITE),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
