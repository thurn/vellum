// Generated from the card store by `just card header`: notes go below the end marker.
//! Jin-Gitaxias, Core Augur {8}{U}{U}
//! Legendary Creature — Phyrexian Praetor, 5/4
//!
//! Flash
//! At the beginning of your end step, draw seven cards.
//! Each opponent's maximum hand size is reduced by seven.
// End of the generated card header.
// Provisional (unread 7acbf8a12153, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JinGitaxiasCoreAugur
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&draw(you(), 7)),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::MaximumHandSize(HandSize::Plus(-7)),
            when: When::AsUsual,
        }),
    ])
    .card();
