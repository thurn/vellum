// Generated from the card store by `just card header`: notes go below the end marker.
//! Hare Apparent {1}{W}
//! Creature — Rabbit Noble, 2/2
//!
//! When this creature enters, create a number of 1/1 white Rabbit creature tokens equal to the
//! number of other creatures you control named Hare Apparent.
//! A deck can have any number of cards named Hare Apparent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RABBIT: CardDef = Token::RabbitToken.card();

const OTHER_HARES: Amount = Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Named(Card::HareApparent),
]))));

pub static CARD: CardDef = Printed::HareApparent
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &RABBIT,
            OTHER_HARES,
            Arrival::NONE,
        )),
        Ability::ANY_NUMBER_IN_DECK,
    ])
    .card()
    .creating(&[&RABBIT]);
