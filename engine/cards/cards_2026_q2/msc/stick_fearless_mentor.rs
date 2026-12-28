// Generated from the card store by `just card header`: notes go below the end marker.
//! Stick, Fearless Mentor {1}{R}
//! Legendary Creature — Human Monk Hero, 2/1
//!
//! First strike
//! Whenever a source you control deals damage to you, exile the top card of your library. You may
//! play it until the end of your next turn. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::StickFearlessMentor
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to(
        Subject::A(Filter::Whose(&Players::You)),
        Players::You,
        false,
    ))
    .triggers_once_each_turn()
    .effect(&sequence(&[
        exile(top_of_library(&you(), 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
