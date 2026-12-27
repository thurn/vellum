// Generated from the card store by `just card header`: notes go below the end marker.
//! Iona, Shield of Emeria {6}{W}{W}{W}
//! Legendary Creature — Angel, 7/7
//!
//! Flying
//! As Iona enters, choose a color.
//! Your opponents can't cast spells of the chosen color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IonaShieldOfEmeria
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastSpells(Filter::Chosen(ChosenKind::Color)),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
