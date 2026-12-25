// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgewall Pack {3}{R}
//! Creature — Dog, 3/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, create a 1/1 black Rat creature token with "This token can't block."
// End of the generated card header.
// Provisional (unread 4ae27c6101b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Edgewall Pack
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::EdgewallPack
    .keywords(Keywords::MENACE)
    .abilities(&[when_enters(&create_tokens(you(), &RAT, 1))])
    .card()
    .creating(&[&RAT]);
