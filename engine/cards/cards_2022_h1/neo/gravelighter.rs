// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravelighter {2}{B}
//! Creature — Spirit, 2/2
//!
//! Flying
//! When this creature enters, draw a card if a creature died this turn. Otherwise, each player
//! sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread 4651cd6cc108, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gravelighter
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&if_else(
        Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &draw(you(), 1),
        &sacrifice_chosen(each_player(), Filter::Types(Types::CREATURE), 1),
    ))])
    .card();
