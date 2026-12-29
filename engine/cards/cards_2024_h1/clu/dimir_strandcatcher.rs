// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Strandcatcher {2}{U/B}{U/B}
//! Creature — Faerie Rogue, 3/3
//!
//! Flying
//! Whenever you attack, surveil X, where X is the number of opponents being attacked.
//! At the beginning of each end step, if three or more cards were put into your graveyard from
//! anywhere other than the battlefield this turn, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::phrases::OPPONENTS_BEING_ATTACKED;

const PUT_THERE_FROM_ELSEWHERE: Amount = Amount::Tally(
    Players::You,
    Tally::ZoneMoves(ZoneMoves::put_into_graveyard_from_elsewhere(&Filter::Not(
        &Filter::Token,
    ))),
    Span::ThisTurn,
);

pub static CARD: CardDef = Printed::DimirStrandcatcher
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .effect(&Effect::Surveil {
                player: you(),
                count: OPPONENTS_BEING_ATTACKED,
            })
            .where_x(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                PUT_THERE_FROM_ELSEWHERE,
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
