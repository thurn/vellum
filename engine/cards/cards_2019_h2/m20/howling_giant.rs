// Generated from the card store by `just card header`: notes go below the end marker.
//! Howling Giant {5}{G}{G}
//! Creature — Giant Druid, 5/5
//!
//! Reach (This creature can block creatures with flying.)
//! When this creature enters, create two 2/2 green Wolf creature tokens.
// End of the generated card header.
// Provisional (unread d9a84efa5b5a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Howling Giant
static WOLF: CardDef = Token::WolfTokenG.card();

pub static CARD: CardDef = Printed::HowlingGiant
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&create_tokens(you(), &WOLF, 2))])
    .card()
    .creating(&[&WOLF]);
