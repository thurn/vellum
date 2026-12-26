// Generated from the card store by `just card header`: notes go below the end marker.
//! Predator's Howl {3}{G}
//! Instant
//!
//! Create a 2/2 green Wolf creature token.
//! Morbid — Create three 2/2 green Wolf creature tokens instead if a creature died this turn.
// End of the generated card header.
// Provisional (unread f9d55fe55d19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Predator's Howl
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::PredatorsHowl
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &create_tokens(you(), &WOLF, 3),
        &create_tokens(you(), &WOLF, 1),
    ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Morbid")])
    .card()
    .creating(&[&WOLF]);
