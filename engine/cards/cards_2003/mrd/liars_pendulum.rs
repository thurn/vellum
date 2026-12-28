// Generated from the card store by `just card header`: notes go below the end marker.
//! Liar's Pendulum {1}
//! Artifact
//!
//! {2}, {T}: Choose a card name. Target opponent guesses whether a card with that name is in your
//! hand. You may reveal your hand. If you do and your opponent guessed wrong, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiarsPendulum
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&Effect::Choice(
                ChoiceEffect::NameCardOpponentGuessesInHand {
                    guesser: target_player(),
                },
            ))],
    )
    .card();
