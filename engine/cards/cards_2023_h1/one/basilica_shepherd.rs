// Generated from the card store by `just card header`: notes go below the end marker.
//! Basilica Shepherd {3}{W}{W}
//! Creature — Phyrexian Angel, 3/3
//!
//! Flying
//! When this creature enters, create two 1/1 colorless Phyrexian Mite artifact creature tokens with
//! toxic 1 and "This token can't block." (Players dealt combat damage by them also get a poison
//! counter.)
// End of the generated card header.
// Provisional (unread 0298af168295, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Basilica Shepherd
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

pub static CARD: CardDef = Printed::BasilicaShepherd
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &PHYREXIAN_MITE, 2))])
    .card()
    .creating(&[&PHYREXIAN_MITE]);
