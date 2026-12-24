// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraben Watcher {2}{W}{W}
//! Creature — Angel, 2/2
//!
//! Flying, vigilance
//! Other nontoken creatures you control get +1/+1 and have vigilance.
// End of the generated card header.
// Provisional (unread 695e3199be93, rulings, ui): `just set debt` says what is left to settle.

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
