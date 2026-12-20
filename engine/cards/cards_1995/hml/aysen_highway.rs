// Generated from the card store by `just card header`: notes go below the end marker.
//! Aysen Highway {3}{W}{W}{W}
//! Enchantment
//!
//! White creatures have plainswalk. (They can't be blocked as long as defending player controls a
//! Plains.)
// End of the generated card header.
// Phase draft 8c862cfe86f3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
