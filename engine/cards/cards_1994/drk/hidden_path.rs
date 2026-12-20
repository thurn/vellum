// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Path {2}{G}{G}{G}{G}
//! Enchantment
//!
//! Green creatures have forestwalk. (They can't be blocked as long as defending player controls a
//! Forest.)
// End of the generated card header.
// Phase draft 78ddc78ecd83: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiddenPath
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::GREEN),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FORESTWALK)],
    })])
    .card();
