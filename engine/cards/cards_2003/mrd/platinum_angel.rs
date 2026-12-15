// Generated from the card store by `just card header`: notes go below the end marker.
//! Platinum Angel {7}
//! Artifact Creature — Angel, 4/4
//!
//! Flying
//! You can't lose the game and your opponents can't win the game.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlatinumAngel
    .keywords(Keywords::FLYING)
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
