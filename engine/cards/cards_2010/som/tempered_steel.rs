// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempered Steel {1}{W}{W}
//! Enchantment
//!
//! Artifact creatures you control get +2/+2.
// End of the generated card header.
// Provisional (unread e943492d6e10, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemperedSteel
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
