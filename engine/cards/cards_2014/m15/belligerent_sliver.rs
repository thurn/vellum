// Generated from the card store by `just card header`: notes go below the end marker.
//! Belligerent Sliver {2}{R}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have menace. (They can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Phase draft 295a936e369d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelligerentSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::MENACE)],
    })])
    .card();
