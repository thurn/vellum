// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt Angel {4}{B}
//! Creature — Angel, 3/3
//!
//! Flying, protection from white
//! When this creature enters, return target blue or red creature card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryptAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::You),
                    Filter::Colors(Colors::BLUE.union(Colors::RED)),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
