// Generated from the card store by `just card header`: notes go below the end marker.
//! Abyssal Persecutor {2}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying, trample
//! You can't win the game and your opponents can't lose the game.
// End of the generated card header.
// Phase draft b1654924c9e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
