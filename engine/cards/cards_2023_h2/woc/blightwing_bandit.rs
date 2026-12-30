// Generated from the card store by `just card header`: notes go below the end marker.
//! Blightwing Bandit {3}{B}
//! Creature — Faerie Rogue, 2/2
//!
//! Flying, deathtouch
//! Whenever you cast your first spell during each opponent's turn, look at the top card of that
//! player's library, then exile it face down. You may play that card for as long as it remains
//! exiled, and mana of any type can be spent to cast it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightwingBandit
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
    )
    .triggers_while(&Condition::TurnOf(Players::EachOpponent))
    .effect(&sequence(&[
        look_at(you(), top_of_library(&OPPONENT_WHOSE_TURN_IT_IS, 1)),
        Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ExileFaceDownSeenBy {
                cards: those(),
                viewer: you(),
            },
        )),
        permit_cast(
            you(),
            those(),
            Duration::Indefinite,
            CastTerms::PLAIN.played().any_mana(),
        ),
    ]))])
    .card();
