// Generated from the card store by `just card header`: notes go below the end marker.
//! Yotian Tactician {2}{W}{U}
//! Creature — Human Soldier, 3/4
//!
//! Other Soldiers you control get +1/+1.
// End of the generated card header.
// Provisional (unread ee705e9a2337, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YotianTactician
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Soldier),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
