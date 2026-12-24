// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Eternal Dawn {4}{W}{W}{W}
//! Creature — Angel, 6/6
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying
//! You can't lose the game and your opponents can't win the game.
// End of the generated card header.
// Provisional (unread db51fc6ed384, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfEternalDawn
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::CANT_LOSE_GAME),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::CANT_WIN_GAME),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
