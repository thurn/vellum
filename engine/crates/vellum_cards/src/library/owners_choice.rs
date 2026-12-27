//! Each owner's choice of the top or bottom of their library for many cards at once, and the
//! return of a card at its owner's next upkeep.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const SPOUTS: &str = names::AETHERSPOUTS;
const TREASON: &str = names::ACT_OF_TREASON;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const SOLDIER: &str = "Soldier Token";
const ELVES: &str = names::LLANOWAR_ELVES;
const RAISE: &str = names::RAISE_THE_ALARM;
const SIGHT: &str = names::FUTURE_SIGHT;
const TITAN: &str = names::PHYTOTITAN;
const SHOCK: &str = names::SHOCK;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLANDS: &[&str] = &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND];
const LIBRARY: &[&str] = &[FOREST, FOREST, FOREST];

/// The attackers' controller chooses for their own cards first. The player whose creature was
/// taken then chooses for it, and it goes to their library.
pub const STOLEN_AND_TOKEN: &[Scenario] = &[Scenario::new(
    "Aetherspouts asks each owner in turn order and moves a stolen creature and a token",
)
.seats(3)
.interaction(&[TREASON, ELVES, GIANT, RAISE])
.permanents(
    P0,
    &[
        Permanent::new(BEARS),
        Permanent::new(GIANT),
        Permanent::token(SOLDIER),
        Permanent::new(MOUNTAIN),
        Permanent::new(MOUNTAIN),
        Permanent::new(MOUNTAIN),
    ],
)
.battlefield(P1, &[ELVES])
.battlefield(P2, ISLANDS)
.hand(P0, &[TREASON])
.hand(P2, &[SPOUTS])
.graveyard(P0, &[RAISE])
.library(P0, &[ISLAND])
.library(P1, &[ISLAND])
.library(P2, LIBRARY)
.actions(&[
    ME.casts(TREASON),
    ME.targets(ELVES),
    Resolve,
    ME.passes(),
    Player(P2).passes(),
    Player(P2).passes(),
    ME.attacks_with(BEARS),
    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
    ME.attacks_with(GIANT),
    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
    ME.attacks_with(SOLDIER),
    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
    ME.attacks_with(ELVES),
    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
    Player(P2).casts(SPOUTS),
    Resolve,
    ME.yes(),
    ME.yes(),
    ME.no(),
    THEM.no(),
    ME.picks(GIANT),
    ME.library_top(&[GIANT, BEARS, ISLAND]),
    // Player 1's turn has begun by now: they drew the Island that was above the Elves.
    THEM.has(Zone::Hand, ISLAND, 1),
    THEM.library_top(&[ELVES]),
    ME.controls(SOLDIER, 0),
])];

/// Two cards at one end are ordered by their owner, the first picked nearest the top.
pub const BOTH_TO_BOTTOM: &[Scenario] =
    &[
        Scenario::new("Aetherspouts lets an owner order the cards they put on the bottom")
            .interaction(&[GIANT])
            .battlefield(P0, &[BEARS, GIANT])
            .battlefield(P1, ISLANDS)
            .hand(P1, &[SPOUTS])
            .library(P0, &[ISLAND])
            .library(P1, LIBRARY)
            .actions(&[
                THEM.passes(),
                THEM.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(GIANT),
                THEM.casts(SPOUTS),
                Resolve,
                ME.no(),
                ME.no(),
                ME.picks(GIANT),
                ME.library_top(&[ISLAND, GIANT, BEARS]),
            ]),
    ];

/// The owner plays with the top card of their library revealed, and puts both attackers there.
pub const REVEALED_TOP: &[Scenario] =
    &[
        Scenario::new("Aetherspouts reveals only the card that ends on top of a revealed library")
            .interaction(&[SIGHT, GIANT])
            .battlefield(P0, &[BEARS, GIANT, SIGHT])
            .battlefield(P1, ISLANDS)
            .hand(P1, &[SPOUTS])
            .library(P0, &[GIANT])
            .library(P1, LIBRARY)
            .hand(P0, &[FOREST])
            .actions(&[
                ME.passes(),
                THEM.passes(),
                THEM.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(GIANT),
                THEM.casts(SPOUTS),
                Resolve,
                ME.yes(),
                ME.yes(),
                ME.picks(BEARS),
                ME.library_top(&[BEARS, GIANT, GIANT]),
                ME.plays(FOREST),
            ]),
    ];

/// The other player's upkeep passes first. The card returns tapped at its owner's.
const RETURNS: &[Scenario] = &[
    Scenario::new("Phytotitan returns tapped at its owner's next upkeep and not before")
        .interaction(&[SHOCK])
        .battlefield(P0, &[TITAN, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .library(P0, LIBRARY)
        .library(P1, LIBRARY)
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(TITAN),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            stack(0),
            ME.has(Zone::Graveyard, TITAN, 1),
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.controls(TITAN, 1),
            ME.tapped(TITAN, 1),
        ]),
    Scenario::new("A stolen Phytotitan returns under its owner's control at their upkeep")
        .interaction(&[TREASON, SHOCK])
        .seats(3)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P2, &[TITAN])
        .hand(P0, &[TREASON, SHOCK])
        .library(P0, LIBRARY)
        .library(P1, LIBRARY)
        .library(P2, LIBRARY)
        .actions(&[
            ME.casts(TREASON),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(TITAN),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            stack(0),
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            Player(P2).controls(TITAN, 1),
            Player(P2).tapped(TITAN, 1),
        ]),
    Scenario::new("Phytotitan exiled from the graveyard stays exiled")
        .interaction(&[SHOCK, names::CREMATE])
        .battlefield(P0, &[TITAN, MOUNTAIN, names::SWAMP])
        .hand(P0, &[SHOCK, names::CREMATE])
        .library(P0, LIBRARY)
        .library(P1, LIBRARY)
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(TITAN),
            Resolve,
            Resolve,
            ME.casts(names::CREMATE),
            ME.targets(TITAN),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.controls(TITAN, 0),
            ME.has(Zone::Exile, TITAN, 1),
        ]),
    Scenario::new("Phytotitan exiled before its death trigger resolves waits for no upkeep")
        .interaction(&[SHOCK, names::CREMATE])
        .battlefield(P0, &[TITAN, MOUNTAIN, names::SWAMP])
        .hand(P0, &[SHOCK, names::CREMATE])
        .library(P0, LIBRARY)
        .library(P1, LIBRARY)
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(TITAN),
            Resolve,
            ME.casts(names::CREMATE),
            ME.targets(TITAN),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            stack(0),
        ]),
    Scenario::new("Phytotitan that came back another way is not returned again")
        .interaction(&[SHOCK, names::REANIMATE])
        .battlefield(P0, &[TITAN, MOUNTAIN, names::SWAMP])
        .hand(P0, &[SHOCK, names::REANIMATE])
        .library(P0, LIBRARY)
        .library(P1, LIBRARY)
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(TITAN),
            Resolve,
            Resolve,
            ME.casts(names::REANIMATE),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.controls(TITAN, 1),
            ME.tapped(TITAN, 0),
        ]),
    Scenario::new("Phytotitan waits past a skipped turn for its owner's next upkeep")
        .interaction(&[SHOCK, names::TIME_VAULT])
        .permanents(
            P0,
            &[
                Permanent::new(TITAN),
                Permanent::new(MOUNTAIN),
                Permanent::new(names::TIME_VAULT).tapped(),
            ],
        )
        .hand(P0, &[SHOCK])
        .library(P0, LIBRARY)
        .library(P1, LIBRARY)
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(TITAN),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::End),
            THEM.passes(),
            ME.picks_up_to(names::TIME_VAULT),
            advance_to(4, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.controls(TITAN, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SPOUTS, STOLEN_AND_TOKEN),
    (SPOUTS, BOTH_TO_BOTTOM),
    (SPOUTS, REVEALED_TOP),
    (TITAN, RETURNS),
];
