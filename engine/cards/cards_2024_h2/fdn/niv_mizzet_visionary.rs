// Generated from the card store by `just card header`: notes go below the end marker.
//! Niv-Mizzet, Visionary {4}{U}{R}
//! Legendary Creature — Dragon Wizard, 5/5
//!
//! Flying
//! You have no maximum hand size.
//! Whenever a source you control deals noncombat damage to an opponent, you draw that many cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::NivMizzetVisionary
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::Whose(&Players::You)),
                Dealing::Noncombat,
                DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NIV: &str = Card::NivMizzetVisionary;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // A spell is a source of damage that is no permanent, and "a source you control"
        // includes it.
        Scenario::new("Niv-Mizzet draws for the damage of its controller's Lightning Bolt")
            .interaction(&[BOLT])
            .battlefield(P0, &[NIV, Card::Mountain])
            .hand(P0, &[BOLT])
            .library(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(17),
                ME.has(Zone::Hand, Card::Island, 3),
            ]),
    ];
}
