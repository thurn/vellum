// Generated from the card store by `just card header`: notes go below the end marker.
//! Keen-Eared Sentry {1}{W}
//! Creature — Human Soldier, 2/1
//!
//! You have hexproof. (You can't be the target of spells or abilities your opponents control.)
//! Each opponent can't venture into the dungeon more than once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeenEaredSentry
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::VentureCap(1),
            when: When::Never,
        }),
    ])
    .card();
