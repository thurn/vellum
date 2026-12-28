//! "The first power-up ability you activate during each of your turns"
//! ([`vellum_card::CostedAbilities::FirstPowerUpFree`]) among several players and once another
//! player controls the permanent that says it, and an ability that triggers on activating a
//! power-up ability ([`vellum_card::Act::ActivatesPowerUp`]).

use vellum_card::CounterKind;
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::library::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

pub(super) const SPIRIT: &str = names::ADVANCING_THE_SPIRIT;
pub(super) const BOY: &str = names::MARVEL_BOY_NOH_VARR;
const BRAWLER: &str = names::BRAVE_BRAWLER;
const ISLAND: &str = names::ISLAND;

/// Only the player who controls the permanent pays {0}, on their own turn.
pub const FREE: &[Scenario] = &[
    POD.titled("Only its controller has the first power-up ability free among three players")
        .interaction(&[BRAWLER, ADELINE, URZA, REKI])
        .battlefield(P0, &[SPIRIT, BRAWLER])
        .battlefield(P1, &[BRAWLER])
        .battlefield(P2, &[BRAWLER])
        .library(P1, &[ISLAND, ISLAND])
        .library(P2, &[ISLAND, ISLAND])
        .actions(&[
            Player(P0).activates(BRAWLER, 0),
            Resolve,
            Player(P0).counters(BRAWLER, CounterKind::PlusOne, 2),
            Player(P0).passes(),
            Player(P0).done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            Player(P1).can_activate(BRAWLER, false),
            Player(P1).passes(),
            Player(P1).done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            Player(P2).can_activate(BRAWLER, false),
        ]),
    Scenario::new("Advancing the Spirit works for the player who takes control of it")
        .interaction(&[BRAWLER, names::CONFISCATE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SPIRIT])
        .battlefield(
            P1,
            &[BRAWLER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .hand(P1, &[names::CONFISCATE])
        .actions(&[
            THEM.casts(names::CONFISCATE),
            THEM.targets(SPIRIT),
            Resolve,
            THEM.activates(BRAWLER, 0),
            Resolve,
            THEM.counters(BRAWLER, CounterKind::PlusOne, 2),
        ]),
];

/// The ability triggers whatever was paid.
pub const WATCHED: &[Scenario] =
    &[
        Scenario::new("Marvel Boy's ability triggers on a power-up ability activated for {0}")
            .interaction(&[BRAWLER, SPIRIT])
            .battlefield(P0, &[SPIRIT, BOY, BRAWLER])
            .actions(&[
                ME.activates(BRAWLER, 0),
                stack(2),
                Resolve,
                ME.counters(BOY, CounterKind::PlusOne, 1),
            ]),
    ];
