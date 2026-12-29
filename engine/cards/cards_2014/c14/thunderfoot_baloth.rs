// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderfoot Baloth {4}{G}{G}
//! Creature — Beast, 5/5
//!
//! Trample
//! Lieutenant — As long as you control your commander, this creature gets +2/+2 and other creatures
//! you control get +2/+2 and have trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderfootBaloth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(YOU_CONTROL_YOUR_COMMANDER),
            modifications: &[Modification::ModifyPt(2, 2)],
        })
        .lieutenant(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: Some(YOU_CONTROL_YOUR_COMMANDER),
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        })
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
