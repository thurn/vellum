// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi, Mage of Zhalfir {2}{U}{U}{U}
//! Legendary Creature — Human Wizard, 3/4
//!
//! Flash
//! Creature cards you own that aren't on the battlefield have flash.
//! Each opponent can cast spells only any time they could cast a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferiMageOfZhalfir
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                creature(),
                yours(),
                Filter::Not(&Filter::InZone(Zone::Battlefield)),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLASH)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastSpells(Filter::Any),
            when: When::OnlyAsSorcery,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
