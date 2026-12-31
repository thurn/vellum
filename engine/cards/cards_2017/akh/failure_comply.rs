// Generated from the card store by `just card header`: notes go below the end marker.
//! Failure {1}{U}
//! Instant
//!
//! Return target spell to its owner's hand.
//!
//! Comply {W}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Choose a card name. Until your next turn, your opponents can't cast spells with the chosen name.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FailureComply,
    PrintedShape::Failure,
    &[
        Printed::Failure.abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&return_to_hand(target()))]),
        Printed::Comply
            .abilities(&[Ability::spell().effect(&sequence(&[
                choose_value(you(), ChosenKind::CardName),
                change_rule(
                    &RuleChange {
                        players: Players::EachOpponent,
                        what: Governed::CastNamed(Named::SpellChosen),
                        when: When::Never,
                    },
                    Duration::UntilYourNextTurn,
                ),
            ]))])
            .casting(&[CastingOption::Aftermath]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("testsplitcardcmcinhand")
        .titled("a split card in hand has both halves' mana value for Transgress the Mind")
        .interaction(&["Transgress the Mind"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &["Swamp", "Swamp"])
        .hand(P0, &["Transgress the Mind"])
        .library(P0, &["Island"; 20])
        .hand(P1, &["Failure // Comply"])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::cast(P0, "Transgress the Mind"),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some("Failure // Comply"),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some("Failure // Comply"),
                count: 1,
            }),
        ])];
}
