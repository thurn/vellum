// Generated from the card store by `just card header`: notes go below the end marker.
//! King of the Pride {2}{W}
//! Creature — Cat, 2/1
//!
//! Other Cats you control get +2/+1.
// End of the generated card header.
// Provisional (unread f13e13f8a4d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KingOfThePride
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Cat),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 1)],
    })])
    .card();
