// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonlair Spider {2}{R}{R}{G}{G}
//! Creature — Spider, 5/6
//!
//! Reach
//! Whenever an opponent casts a spell, create a 1/1 green Insect creature token.
// End of the generated card header.
// Provisional (unread eac023126704, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dragonlair Spider
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::DragonlairSpider
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .effect(&create_tokens(you(), &INSECT, 1)),
    ])
    .card()
    .creating(&[&INSECT]);
