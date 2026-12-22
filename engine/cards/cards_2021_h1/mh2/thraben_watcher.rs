// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraben Watcher {2}{W}{W}
//! Creature — Angel, 2/2
//!
//! Flying, vigilance
//! Other nontoken creatures you control get +1/+1 and have vigilance.
// End of the generated card header.
// Phase draft 695e3199be93: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrabenWatcher
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Token),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .card();
