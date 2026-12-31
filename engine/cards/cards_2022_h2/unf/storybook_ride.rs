// Generated from the card store by `just card header`: notes go below the end marker.
//! Storybook Ride
//! Artifact — Attraction
//!
//! Visit — Exile the top X cards of your library, where X is the number of Attractions you've
//! visited this turn (including this one). You may play those cards this turn. At the beginning of
//! the next end step, if any of those cards remain exiled, put them on the bottom of your library
//! in any order.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StorybookRide
    .abilities(&[
        visit(&sequence(&[
            exile(top_of_library_amount(
                &Players::You,
                &Amount::Tally(Players::You, Tally::AttractionsVisited, Span::ThisTurn),
            )),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
            delay_with(1, those()),
        ])),
        // A card that was played is a new object, so it is no longer one of those carried.
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Carried),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&put_into_library(
                Objects::Carried,
                LibraryPosition::BottomAnyOrder,
            )),
    ])
    .card();
