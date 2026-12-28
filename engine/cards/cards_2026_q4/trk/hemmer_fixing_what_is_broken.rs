// Generated from the card store by `just card header`: notes go below the end marker.
//! Hemmer, Fixing What Is Broken {W}{U}
//! Legendary Creature — Aenar Artificer, 2/3
//!
//! During your turn, Spacecraft you control have hexproof. (They can't be the targets of spells or
//! abilities your opponents control.)
//! Whenever Hemmer becomes tapped, draw a card, then discard a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HemmerFixingWhatIsBroken
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Spacecraft),
            ])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::triggered(&Trigger::BECOMES_TAPPED)
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
