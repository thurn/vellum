// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Golem {5}
//! Artifact Creature — Golem, 3/3
//!
//! As long as this creature is enchanted, it gets +2/+2 and has flying, first strike, and trample.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranGolem
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(
            Objects::This,
            Filter::Enchanted { ours: false },
        )),
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(
                Keywords::FLYING
                    .union(Keywords::FIRST_STRIKE)
                    .union(Keywords::TRAMPLE),
            ),
        ],
    })])
    .card();
