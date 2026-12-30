// Generated from the card store by `just card header`: notes go below the end marker.
//! Faldorn, Dread Wolf Herald {1}{R}{G}
//! Legendary Creature — Human Druid, 3/3
//!
//! Whenever you cast a spell from exile or a land you control enters from exile, create a 2/2 green
//! Wolf creature token.
//! {1}, {T}, Discard a card: Exile the top card of your library. You may play it this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

// Token printings as made by: Faldorn, Dread Wolf Herald
static WOLF: CardDef = Token::WolfToken.card();

/// "Or a land you control enters from exile", whether or not it was played.
static LAND_FROM_EXILE: Trigger = Trigger::of(
    TriggerEvent::EntersFrom(Zone::Exile),
    Subject::A(Filter::All(&[land(), yours()])),
);

pub static CARD: CardDef =
    Printed::FaldornDreadWolfHerald
        .abilities(&[
            Ability::triggered(
                &const {
                    Trigger::casts_from(Players::You, Filter::Any, Zone::Exile)
                        .also(&LAND_FROM_EXILE)
                },
            )
            .effect(&create_tokens(you(), &WOLF, 1)),
            Ability::activated(Cost::of(
                mana("{1}"),
                &[CostPart::TAP, CostPart::discard(Filter::Any)],
            ))
            .effect(&sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ])),
        ])
        .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
        .card()
        .creating(&[&WOLF]);
