// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallows Warden {4}{W}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Other Spirit creatures you control get +0/+1.
// End of the generated card header.
// Provisional (unread ee4e39370157, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GallowsWarden
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Spirit),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
