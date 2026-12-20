// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumithread Field {1}{W}
//! Enchantment
//!
//! Creatures you control get +0/+1.
//! Morph {1}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft a6aede7fb34d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LumithreadField
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{W}")))])
    .card();
