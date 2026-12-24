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
    const FANATIC: &str = Card::MoggFanatic;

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
        // The Fanatic is in the graveyard as its ability deals the damage, and is still a
        // source Niv-Mizzet's controller controlled as it last existed (see CR 608.2h).
        Scenario::new("Niv-Mizzet draws for the damage of a Mogg Fanatic sacrificed to deal it")
            .interaction(&[FANATIC])
            .battlefield(P0, &[NIV, FANATIC])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(FANATIC, 0),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(19),
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
    ];
}
