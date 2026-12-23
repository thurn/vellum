// Generated from the card store by `just card header`: notes go below the end marker.
//! Messenger Hawk {2}{U/B}
//! Creature — Bird Scout, 1/2
//!
//! Flying
//! When this creature enters, create a Clue token. (It's an artifact with "{2}, Sacrifice this
//! token: Draw a card.")
//! This creature gets +2/+0 as long as you've drawn two or more cards this turn.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

const DREW_TWO: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::MessengerHawk
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &CLUE, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(DREW_TWO),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .card()
    .creating(&[&CLUE]);
