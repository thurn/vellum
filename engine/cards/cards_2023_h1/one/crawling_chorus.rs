// Generated from the card store by `just card header`: notes go below the end marker.
//! Crawling Chorus {W}
//! Creature — Phyrexian Horror, 1/1
//!
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! When this creature dies, create a 1/1 colorless Phyrexian Mite artifact creature token with
//! toxic 1 and "This token can't block."
// End of the generated card header.
// Provisional (unread d86fa0a2f638, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Crawling Chorus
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

pub static CARD: CardDef = Printed::CrawlingChorus
    .abilities(&[
        Ability::toxic(1),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &PHYREXIAN_MITE, 1)),
    ])
    .card()
    .creating(&[&PHYREXIAN_MITE]);
