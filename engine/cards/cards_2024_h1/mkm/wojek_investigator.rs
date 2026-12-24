// Generated from the card store by `just card header`: notes go below the end marker.
//! Wojek Investigator {2}{W}
//! Creature — Angel Detective, 2/4
//!
//! Flying, vigilance
//! At the beginning of your upkeep, investigate once for each opponent who has more cards in hand
//! than you. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this
//! token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};

/// "Who has more cards in hand than you", asked of each opponent in turn.
const MORE_CARDS: Condition = Condition::Compare(
    Amount::Count(&hand_of(&Players::ThatPlayer)),
    Comparison::MoreThan,
    Amount::Count(&hand_of(&Players::You)),
);

pub static CARD: CardDef = Printed::WojekInvestigator
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::ForEachPlayer {
                players: Players::EachOpponent,
                starting_with_you: false,
                effect: &Effect::If {
                    condition: MORE_CARDS,
                    then: &investigate(),
                    otherwise: None,
                },
            },
        ),
    ])
    .card()
    .creating(&[&CLUE]);
