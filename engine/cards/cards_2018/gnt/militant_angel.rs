// Generated from the card store by `just card header`: notes go below the end marker.
//! Militant Angel {3}{W}{W}
//! Creature — Angel, 3/4
//!
//! Flying, lifelink
//! When this creature enters, create a number of 2/2 white Knight creature tokens with vigilance
//! equal to the number of opponents you attacked this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

/// The players you attacked this turn.
const ATTACKED: Amount =
    Amount::Tally(Players::You, Tally::OpponentsAttacked, Span::ThisTurn);

pub static CARD: CardDef = Printed::MilitantAngel
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[when_enters(&create_tokens_arriving(
        you(),
        &KNIGHT,
        ATTACKED,
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&KNIGHT]);
