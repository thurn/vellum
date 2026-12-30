// Generated from the card store by `just card header`: notes go below the end marker.
//! Skittish Kavu {1}{R}
//! Creature — Kavu, 1/1
//!
//! This creature gets +1/+1 as long as no opponent controls a white or blue creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkittishKavu
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    creature(),
                    Filter::Colors(Colors::WHITE.union(Colors::BLUE)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            }),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
