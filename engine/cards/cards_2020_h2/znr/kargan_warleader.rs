// Generated from the card store by `just card header`: notes go below the end marker.
//! Kargan Warleader {1}{R}{W}
//! Creature — Human Warrior, 3/3
//!
//! Other Warriors you control get +1/+1.
// End of the generated card header.
// Provisional (unread e23f8d59d69f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarganWarleader
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Warrior),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
