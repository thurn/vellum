// Generated from the card store by `just card header`: notes go below the end marker.
//! Virulent Plague {2}{B}
//! Enchantment
//!
//! Creature tokens get -2/-2.
// End of the generated card header.
// Phase draft 49c619ef6beb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VirulentPlague
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Token,
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(-2, -2)],
    })])
    .card();
