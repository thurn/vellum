// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Veteran {R}{W}
//! Creature — Human Knight, 2/2
//!
//! Other Knights you control get +1/+1.
// End of the generated card header.
// Provisional (unread 88b3102cab53, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiringVeteran
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Knight),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
