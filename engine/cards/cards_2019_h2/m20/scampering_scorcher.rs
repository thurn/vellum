// Generated from the card store by `just card header`: notes go below the end marker.
//! Scampering Scorcher {3}{R}
//! Creature — Elemental, 1/1
//!
//! When this creature enters, create two 1/1 red Elemental creature tokens. Elementals you control
//! gain haste until end of turn. (They can attack and {T} this turn.)
// End of the generated card header.
// Provisional (unread 476c7009296f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Scampering Scorcher
static ELEMENTAL: CardDef = Token::ElementalToken.card();

pub static CARD: CardDef = Printed::ScamperingScorcher
    .abilities(&[when_enters(&sequence(&[
        create_tokens(you(), &ELEMENTAL, 2),
        modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elemental),
            ])),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card()
    .creating(&[&ELEMENTAL]);
