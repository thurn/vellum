// Generated from the card store by `just card header`: notes go below the end marker.
//! Florian, Voldaren Scion {1}{B}{R}
//! Legendary Creature — Vampire Noble, 3/3
//!
//! First strike
//! At the beginning of each of your postcombat main phases, look at the top X cards of your
//! library, where X is the total amount of life your opponents lost this turn. Exile one of those
//! cards and put the rest on the bottom of your library in a random order. You may play the exiled
//! card this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_ONE: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::Exile,
    different: None,
};

pub static CARD: CardDef = Printed::FlorianVoldarenScion
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PostcombatMain, Players::You)).effect(
            &sequence(&[
                dig_looking(
                    you(),
                    Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
                    Taken::Choose(&EXILE_ONE),
                    LibraryRest::Bottom(LibraryOrder::Random),
                ),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ]),
        ),
    ])
    .card();
