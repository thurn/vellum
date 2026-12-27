// Generated from the card store by `just card header`: notes go below the end marker.
//! Caterwauling Boggart {3}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! Goblins you control and Elementals you control have menace. (They can't be blocked except by two
//! or more creatures.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaterwaulingBoggart
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Goblin),
                Filter::Subtype(Subtype::Elemental),
            ]),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::MENACE)],
    })])
    .card();
