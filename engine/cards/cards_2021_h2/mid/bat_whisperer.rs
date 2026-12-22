// Generated from the card store by `just card header`: notes go below the end marker.
//! Bat Whisperer {3}{B}
//! Creature — Vampire, 4/2
//!
//! When this creature enters, if an opponent lost life this turn, create a 1/1 black Bat creature
//! token with flying.
// End of the generated card header.
// Phase draft 0ef7c89bc3ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Bat Whisperer
static BAT: CardDef = Token::BatToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BatWhisperer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&create_tokens(you(), &BAT, 1))])
    .card()
    .creating(&[&BAT]);
