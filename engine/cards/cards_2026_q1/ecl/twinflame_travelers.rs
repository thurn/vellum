// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinflame Travelers {2}{U}{R}
//! Creature — Elemental Sorcerer, 3/3
//!
//! Flying
//! If a triggered ability of another Elemental you control triggers, it triggers an additional
//! time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwinflameTravelers
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::TriggersAgain {
            sources: TriggerSources::Permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elemental),
            ])),
            cause: TriggerCause::Any,
            spells: false,
            another: true,
        },
        when: When::AsUsual,
    })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
