// Generated from the card store by `just card header`: notes go below the end marker.
//! Akal Pakal, First Among Equals {2}{U}
//! Legendary Creature — Human Advisor, 1/5
//!
//! At the beginning of each player's end step, if an artifact entered the battlefield under your
//! control this turn, look at the top two cards of your library. Put one of them into your hand and
//! the other into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkalPakalFirstAmongEquals
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::ArtifactsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&dig_choose(
                you(),
                2,
                &Choose {
                    count: 1,
                    up_to: false,
                    filter: Filter::Any,
                    to: PutTo::Hand { reveal: false },
                    different: None,
                },
                LibraryRest::Graveyard,
            )),
    ])
    .card();
