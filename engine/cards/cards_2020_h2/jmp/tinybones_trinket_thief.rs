// Generated from the card store by `just card header`: notes go below the end marker.
//! Tinybones, Trinket Thief {1}{B}
//! Legendary Creature — Skeleton Rogue, 1/2
//!
//! At the beginning of each end step, if an opponent discarded a card this turn, you draw a card
//! and you lose 1 life.
//! {4}{B}{B}: Each opponent with no cards in hand loses 10 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AN_OPPONENT_DISCARDED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
    ),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

static NO_CARDS_IN_HAND: Condition = Condition::Compare(
    Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
    Comparison::Equal,
    Amount::Fixed(0),
);
static EMPTY_HANDED: Players = Players::Who(&Players::EachOpponent, &NO_CARDS_IN_HAND);

pub static CARD: CardDef = Printed::TinybonesTrinketThief
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&AN_OPPONENT_DISCARDED)
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::activated(Cost::mana(mana("{4}{B}{B}")))
            .effect(&lose_life(EMPTY_HANDED, 10)),
    ])
    .card();
