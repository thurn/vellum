// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Path {2}{G}{G}{G}{G}
//! Enchantment
//!
//! Green creatures have forestwalk. (They can't be blocked as long as defending player controls a
//! Forest.)
// End of the generated card header.
// Provisional (unread 78ddc78ecd83, rulings, ui): `just set debt` says what is left to settle.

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
