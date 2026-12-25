// Generated from the card store by `just card header`: notes go below the end marker.
//! Changeling Outcast {B}
//! Creature — Shapeshifter, 1/1
//!
//! Changeling (This card is every creature type.)
//! This creature can't block and can't be blocked.
// End of the generated card header.
// Provisional (unread af6e57685d1e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChangelingOutcast
    .keywords(Keywords::CHANGELING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
