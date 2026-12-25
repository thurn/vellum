// Generated from the card store by `just card header`: notes go below the end marker.
//! Squirrel Sovereign {1}{G}
//! Creature — Squirrel Noble, 2/2
//!
//! Other Squirrels you control get +1/+1.
// End of the generated card header.
// Provisional (unread e5935c553182, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquirrelSovereign
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Squirrel),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
