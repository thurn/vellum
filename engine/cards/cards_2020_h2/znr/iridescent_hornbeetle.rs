// Generated from the card store by `just card header`: notes go below the end marker.
//! Iridescent Hornbeetle {4}{G}
//! Creature — Insect, 3/4
//!
//! At the beginning of your end step, create a 1/1 green Insect creature token for each +1/+1
//! counter you've put on creatures under your control this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::IridescentHornbeetle
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &INSECT,
                Amount::Tally(
                    Players::You,
                    Tally::PlusOnePlacedOnOwnCreatures,
                    Span::ThisTurn,
                ),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&INSECT]);
