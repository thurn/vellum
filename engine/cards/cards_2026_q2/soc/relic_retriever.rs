// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Retriever {1}{R}
//! Creature — Spirit Monkey, 2/1
//!
//! First strike
//! At the beginning of each end step, if a card left your graveyard this turn, create a Treasure
//! token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 1e5829f7472f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::RelicRetriever
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsLeftGraveyard, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
