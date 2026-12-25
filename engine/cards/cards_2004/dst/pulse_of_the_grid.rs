// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulse of the Grid {1}{U}{U}
//! Instant
//!
//! Draw two cards, then discard a card. Then if an opponent has more cards in hand than you, return
//! Pulse of the Grid to its owner's hand.
// End of the generated card header.
// Provisional (unread 7534779d23bf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PulseOfTheGrid
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        discard(you(), 1),
        if_then(
            Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&hand_of(&Players::You)),
                ),
                Comparison::MoreThan,
                Amount::Count(&hand_of(&Players::You)),
            ),
            &return_to_hand(this()),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::StopThen])
        .refers(&[(1, Reference::It)])])
    .card();
