// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Devourer {2}{U}{U}
//! Creature — Beast, 4/4
//!
//! Flying
//! Your maximum hand size is reduced by four.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtDevourer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MaximumHandSize(HandSize::Plus(-4)),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEVOURER: &str = Card::ThoughtDevourer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Thought Devourer leaves three of five cards at cleanup")
            .at(1, P0, TurnStep::End)
            .battlefield(P0, &[DEVOURER])
            .hand(P0, &[Card::Island; 5])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                ME.has_cards(Zone::Hand, 3),
                ME.has_cards(Zone::Graveyard, 2),
            ]),
        Scenario::new("Thought Devourer leaves the opponent's hand limit at seven")
            .at(1, P0, TurnStep::End)
            .battlefield(P1, &[DEVOURER])
            .hand(P0, &[Card::Island; 9])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                ME.has_cards(Zone::Hand, 7),
                ME.has_cards(Zone::Graveyard, 2),
            ]),
        Scenario::new("Two Thought Devourers leave no cards at cleanup")
            .at(1, P0, TurnStep::End)
            .battlefield(P0, &[DEVOURER; 2])
            .hand(P0, &[Card::Island; 5])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Graveyard, 5),
            ]),
        Scenario::new("Wizard Class leaves no hand limit for Thought Devourer to reduce")
            .interaction(&[Card::WizardClass])
            .at(1, P0, TurnStep::End)
            .battlefield(P0, &[Card::WizardClass, DEVOURER])
            .hand(P0, &[Card::Island; 9])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                ME.has_cards(Zone::Hand, 9),
                ME.has_cards(Zone::Graveyard, 0),
            ]),
    ];
}
