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
