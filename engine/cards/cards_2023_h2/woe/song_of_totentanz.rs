// Generated from the card store by `just card header`: notes go below the end marker.
//! Song of Totentanz {X}{R}
//! Sorcery
//!
//! Create X 1/1 black Rat creature tokens with "This token can't block." Creatures you control gain
//! haste until end of turn.
// End of the generated card header.
// Provisional (unread 88b2a257cb2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Song of Totentanz
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::SongOfTotentanz
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(you(), &RAT, Amount::X, Arrival::NONE),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card()
    .creating(&[&RAT]);
