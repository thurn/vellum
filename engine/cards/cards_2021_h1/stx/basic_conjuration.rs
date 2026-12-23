// Generated from the card store by `just card header`: notes go below the end marker.
//! Basic Conjuration {1}{G}{G}
//! Sorcery — Lesson
//!
//! Look at the top six cards of your library. You may reveal a creature card from among them and
//! put it into your hand. Put the rest on the bottom of your library in a random order. You gain 3
//! life.
// End of the generated card header.
// Phase draft d2ae9d937796: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasicConjuration
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig(
            you(),
            6,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
            LibraryOrder::Random,
        ),
        gain_life(you(), 3),
    ]))])
    .card();
