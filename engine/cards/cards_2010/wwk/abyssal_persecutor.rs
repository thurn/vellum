// Generated from the card store by `just card header`: notes go below the end marker.
//! Abyssal Persecutor {2}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying, trample
//! You can't win the game and your opponents can't lose the game.
// End of the generated card header.
// Provisional (unread b1654924c9e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbyssalPersecutor
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::CANT_WIN_GAME),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::CANT_LOSE_GAME),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
