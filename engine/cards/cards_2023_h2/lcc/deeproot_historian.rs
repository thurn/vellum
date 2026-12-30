// Generated from the card store by `just card header`: notes go below the end marker.
//! Deeproot Historian {3}{G}
//! Creature — Merfolk Druid, 3/3
//!
//! Merfolk and Druid cards in your graveyard have retrace. (You may cast cards with retrace from
//! your graveyard by discarding a land card in addition to paying their other costs.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeeprootHistorian
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Merfolk),
                Filter::Subtype(Subtype::Druid),
            ]),
            Filter::Whose(&Players::You),
            Filter::InZone(Zone::Graveyard),
        ])),
        condition: None,
        modifications: &[Modification::GrantRetrace],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
