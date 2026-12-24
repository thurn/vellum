// Generated from the card store by `just card header`: notes go below the end marker.
//! Castle {3}{W}
//! Enchantment
//!
//! Untapped creatures you control get +0/+2.
// End of the generated card header.
// Provisional (unread 01439e87641c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Castle
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Not(&Filter::Tapped),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();
