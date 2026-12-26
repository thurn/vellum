// Generated from the card store by `just card header`: notes go below the end marker.
//! Detective of the Month {2}{U}
//! Creature — Human Detective, 2/3
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! As long as you have the city's blessing, Detectives you control can't be blocked.
//! Whenever you draw your second card each turn, create a 2/2 white and blue Detective creature
//! token.
// End of the generated card header.
// Provisional (unread 48bf2552e4af, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Detective of the Month
static DETECTIVE: CardDef = Token::DetectiveToken.card();

pub static CARD: CardDef =
    Printed::DetectiveOfTheMonth
        .keywords(Keywords::ASCEND)
        .abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Detective),
                ]))),
                when: When::AsUsual,
            })
            .only_if(&Condition::Holds(
                Players::You,
                PlayerDesignation::CitysBlessing,
            )),
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &DETECTIVE, 1)),
        ])
        .card()
        .creating(&[&DETECTIVE]);
