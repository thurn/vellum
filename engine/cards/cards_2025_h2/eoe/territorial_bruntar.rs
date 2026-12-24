// Generated from the card store by `just card header`: notes go below the end marker.
//! Territorial Bruntar {4}{R}{R}
//! Creature — Beast, 6/6
//!
//! Reach
//! Landfall — Whenever a land you control enters, exile cards from the top of your library until
//! you exile a nonland card. You may cast that card this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerritorialBruntar
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .landfall()
    .effect(&Effect::ExileUntil {
        player: Players::You,
        matching: ExileMatch::Card {
            filter: nonland(),
            below: None,
        },
        when_found: &permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.worded_this_turn(),
        ),
    })])
    .card();
