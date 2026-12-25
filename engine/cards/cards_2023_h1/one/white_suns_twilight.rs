// Generated from the card store by `just card header`: notes go below the end marker.
//! White Sun's Twilight {X}{W}{W}
//! Sorcery
//!
//! You gain X life. Create X 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and
//! "This token can't block." If X is 5 or more, destroy all other creatures. (Players dealt combat
//! damage by a creature with toxic 1 also get a poison counter.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: White Sun's Twilight
static PHYREXIAN_MITE: CardDef = Token::PhyrexianMiteToken
    .abilities(&[
        Ability::toxic(1),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
    ])
    .card();

pub static CARD: CardDef = Printed::WhiteSunsTwilight
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::GainLife {
            player: you(),
            amount: Amount::X,
        },
        create_tokens_arriving(you(), &PHYREXIAN_MITE, Amount::X, Arrival::NONE),
        if_then(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(5)),
            &destroy(except_those(&permanents(Filter::Types(Types::CREATURE)))),
        ),
    ]))])
    .card()
    .creating(&[&PHYREXIAN_MITE]);
