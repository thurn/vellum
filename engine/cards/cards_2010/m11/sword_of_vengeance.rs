// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Vengeance {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has first strike, vigilance, trample, and haste.
//! Equip {3}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwordOfVengeance
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(
                    Keywords::FIRST_STRIKE
                        .union(Keywords::VIGILANCE)
                        .union(Keywords::TRAMPLE)
                        .union(Keywords::HASTE),
                ),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
