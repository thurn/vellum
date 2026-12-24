// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunset Revelry {1}{W}
//! Sorcery
//!
//! If an opponent has more life than you, you gain 4 life.
//! If an opponent controls more creatures than you, create two 1/1 white Human creature tokens.
//! If an opponent has more cards in hand than you, draw a card.
// End of the generated card header.
// Provisional (unread ead57ac84f5b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sunset Revelry
static HUMAN: CardDef = Token::HumanTokenW.card();

pub static CARD: CardDef = Printed::SunsetRevelry
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(
            Condition::Compare(
                Amount::Most(Players::EachOpponent, &Amount::Life(Players::You)),
                Comparison::MoreThan,
                Amount::Life(Players::You),
            ),
            &gain_life(you(), 4),
        ),
        if_then(
            Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
                Comparison::MoreThan,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            ),
            &create_tokens(you(), &HUMAN, 2),
        ),
        if_then(
            Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&hand_of(&Players::You)),
                ),
                Comparison::MoreThan,
                Amount::Count(&hand_of(&Players::You)),
            ),
            &draw(you(), 1),
        ),
    ]))])
    .card()
    .creating(&[&HUMAN]);
