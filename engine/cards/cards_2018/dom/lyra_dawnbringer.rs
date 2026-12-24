// Generated from the card store by `just card header`: notes go below the end marker.
//! Lyra Dawnbringer {3}{W}{W}
//! Legendary Creature — Angel, 5/5
//!
//! Flying
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Other Angels you control get +1/+1 and have lifelink.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LyraDawnbringer
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Angel),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::LIFELINK),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
