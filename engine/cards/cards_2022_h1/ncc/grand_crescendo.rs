// Generated from the card store by `just card header`: notes go below the end marker.
//! Grand Crescendo {X}{W}{W}
//! Instant
//!
//! Create X 1/1 green and white Citizen creature tokens. Creatures you control gain indestructible
//! until end of turn.
// End of the generated card header.
// Phase draft 9aedff4b1d9d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Grand Crescendo
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::GrandCrescendo
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(you(), &CITIZEN, Amount::X, Arrival::NONE),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card()
    .creating(&[&CITIZEN]);
