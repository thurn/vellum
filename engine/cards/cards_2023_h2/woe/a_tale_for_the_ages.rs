// Generated from the card store by `just card header`: notes go below the end marker.
//! A Tale for the Ages {1}{W}
//! Enchantment
//!
//! Enchanted creatures you control get +2/+2.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ATaleForTheAges
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            creature(),
            yours(),
            Filter::Enchanted { ours: false },
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
