// Generated from the card store by `just card header`: notes go below the end marker.
//! Felhide Petrifier {2}{B}
//! Creature — Minotaur Warrior, 2/3
//!
//! Deathtouch
//! Other Minotaur creatures you control have deathtouch.
// End of the generated card header.
// Provisional (unread b604e0e70c3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FelhidePetrifier
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Minotaur),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
    })])
    .card();
