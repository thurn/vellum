// Generated from the card store by `just card header`: notes go below the end marker.
//! Caller of the Claw {2}{G}
//! Creature — Elf, 2/2
//!
//! Flash
//! When this creature enters, create a 2/2 green Bear creature token for each nontoken creature put
//! into your graveyard from the battlefield this turn.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Caller of the Claw
static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = Printed::CallerOfTheClaw
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&create_tokens_arriving(
        you(),
        &BEAR,
        Amount::Tally(
            Players::You,
            Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
                Some(Zone::Battlefield),
            )),
            Span::ThisTurn,
        ),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&BEAR]);
