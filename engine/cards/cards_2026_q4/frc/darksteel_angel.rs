// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Angel {9}
//! Artifact Creature — Angel, 4/4
//!
//! Flying, indestructible
//! You can't lose the game and your opponents can't win the game.
//! Creatures you control can't have -1/-1 counters put on them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelAngel
    .keywords(Keywords::FLYING.union(Keywords::INDESTRUCTIBLE))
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
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                rule: PermanentRule::CantGetCounters(CounterKind::MinusOne),
            },
            when: When::AsUsual,
        }),
    ])
    .card();
