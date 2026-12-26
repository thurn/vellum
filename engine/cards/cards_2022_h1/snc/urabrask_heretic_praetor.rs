// Generated from the card store by `just card header`: notes go below the end marker.
//! Urabrask, Heretic Praetor {3}{R}{R}
//! Legendary Creature — Phyrexian Praetor, 4/4
//!
//! Haste
//! At the beginning of your upkeep, exile the top card of your library. You may play it this turn.
//! At the beginning of each opponent's upkeep, the next time they would draw a card this turn,
//! instead they exile the top card of their library. They may play it this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Exile the top card of [their] library. [They] may play it this turn."
const fn exile_and_play(library: &'static Players, player: Players) -> [Effect; 2] {
    [
        exile(top_of_library(library, 1)),
        permit_cast(
            player,
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played().worded_this_turn(),
        ),
    ]
}

pub static CARD: CardDef = Printed::UrabraskHereticPraetor
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sequence(&exile_and_play(&you(), you()))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
            &replace_next_draw(
                that_player(),
                &sequence(&exile_and_play(&that_player(), that_player())),
            ),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
