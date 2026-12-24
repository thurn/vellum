// Generated from the card store by `just card header`: notes go below the end marker.
//! Aysen Highway {3}{W}{W}{W}
//! Enchantment
//!
//! White creatures have plainswalk. (They can't be blocked as long as defending player controls a
//! Plains.)
// End of the generated card header.
// Provisional (unread 8c862cfe86f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AysenHighway
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::WHITE),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::PLAINSWALK)],
    })])
    .card();
