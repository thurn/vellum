// Generated from the card store by `just card header`: notes go below the end marker.
//! Snarling Warg {3}{B}
//! Creature — Wolf, 3/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! As long as you control a Goblin or Orc, this creature gets +1/+0.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnarlingWarg
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Goblin),
                        Filter::Subtype(Subtype::Orc),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
