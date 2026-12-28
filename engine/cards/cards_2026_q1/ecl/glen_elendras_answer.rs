// Generated from the card store by `just card header`: notes go below the end marker.
//! Glen Elendra's Answer {2}{U}{U}
//! Instant
//!
//! This spell can't be countered.
//! Counter all spells your opponents control and all abilities your opponents control. Create a 1/1
//! blue and black Faerie creature token with flying for each spell and ability countered this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GlenElendrasAnswer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell().effect(&sequence(&[
            Effect::OnStack(StackEffect::CounterOpposingEntries),
            create_tokens_arriving(you(), &FAERIE, Amount::ThatMany, Arrival::NONE),
        ])),
    ])
    .card()
    .creating(&[&FAERIE]);
