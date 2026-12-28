// Generated from the card store by `just card header`: notes go below the end marker.
//! Patagia Viper {3}{G}
//! Creature — Snake, 2/1
//!
//! Flying
//! When this creature enters, create two 1/1 green and blue Snake creature tokens.
//! When this creature enters, sacrifice it unless {U} was spent to cast it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Patagia Viper
static SNAKE: CardDef = Token::SnakeToken.card();

pub static CARD: CardDef = Printed::PatagiaViper
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &SNAKE, 2)),
        when_enters(&if_then(
            Condition::Not(&Condition::SpentMana(mana("{U}"))),
            &sacrifice(this()),
        )),
    ])
    .card()
    .creating(&[&SNAKE]);
