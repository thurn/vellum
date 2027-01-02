//! [`vellum_card::JointChoice`]: offers and picks that every player concerned makes before
//! anything happens ([CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)), with
//! refusals, players with nothing to pick and three seats.

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use crate::names;

const BEARS: &str = names::GRIZZLY_BEARS;
const THOPTER: &str = names::ORNITHOPTER;
const EXHUME: &str = names::EXHUME;
const SHELL: &str = names::SADISTIC_SHELL_GAME;
const DISORIENT: &str = names::DISORIENTING_CHOICE;
const BUNNIES: &str = names::TEMPT_WITH_BUNNIES;
const DISCOVERY: &str = names::TEMPT_WITH_DISCOVERY;
const TRUCE: &str = names::TEMPORARY_TRUCE;
const KWAIN: &str = names::KWAIN_ITINERANT_MEDDLER;
const OFFERING: &str = names::INTELLECTUAL_OFFERING;
const FRONTIERS: &str = names::NEW_FRONTIERS;
const FOREST: &str = names::FOREST;
const SWAMPS: &[&str] = &[names::SWAMP; 5];
const FORESTS: &[&str] = &[FOREST; 4];
const PLAINS: &[&str] = &[names::PLAINS; 3];
const DECK: &[&str] = &[FOREST; 6];

/// The third player of a three-seat game.
const THIRD: Player = Player(P2);

const EXHUMING: &[Scenario] = &[
    Scenario::new("Exhume returns one creature card of each player's choice at once")
        .battlefield(P0, SWAMPS)
        .hand(P0, &[EXHUME])
        .graveyard(P0, &[BEARS, THOPTER])
        .graveyard(P1, &[THOPTER, BEARS])
        .actions(&[
            ME.casts(EXHUME),
            Resolve,
            ME.picks(BEARS),
            THEM.picks(THOPTER),
            ME.controls(BEARS, 1),
            ME.has(Zone::Graveyard, THOPTER, 1),
            THEM.controls(THOPTER, 1),
        ]),
    Scenario::new("Exhume passes over a player with no creature card")
        .battlefield(P0, SWAMPS)
        .hand(P0, &[EXHUME])
        .graveyard(P1, &[BEARS, THOPTER])
        .actions(&[
            ME.casts(EXHUME),
            Resolve,
            THEM.picks(BEARS),
            THEM.controls(BEARS, 1),
        ]),
];

const SHELLING: &[Scenario] =
    &[
        Scenario::new("Sadistic Shell Game destroys a creature picked twice once")
            .seats(3)
            .battlefield(P0, SWAMPS)
            .hand(P0, &[SHELL])
            .battlefield(P1, &[BEARS])
            .battlefield(P2, &[THOPTER])
            .actions(&[
                ME.casts(SHELL),
                Resolve,
                THEM.picks(BEARS),
                THIRD.picks(BEARS),
                ME.picks(BEARS),
                THEM.has(Zone::Graveyard, BEARS, 1),
                THIRD.controls(THOPTER, 1),
            ]),
    ];

const DISORIENTING: &[Scenario] = &[
    Scenario::new("Disorienting Choice finds a land for a permanent its controller keeps")
        .battlefield(P0, FORESTS)
        .hand(P0, &[DISORIENT])
        .library(P0, DECK)
        .battlefield(P1, &[THOPTER])
        .actions(&[
            ME.casts(DISORIENT),
            ME.target_count(1),
            Resolve,
            THEM.no(),
            ME.picks_up_to(FOREST),
            THEM.controls(THOPTER, 1),
            ME.controls(FOREST, 5),
        ]),
    Scenario::new("Disorienting Choice finds no land once the permanent is exiled")
        .battlefield(P0, FORESTS)
        .hand(P0, &[DISORIENT])
        .library(P0, DECK)
        .battlefield(P1, &[THOPTER])
        .actions(&[
            ME.casts(DISORIENT),
            ME.target_count(1),
            Resolve,
            THEM.yes(),
            THEM.has(Zone::Exile, THOPTER, 1),
            ME.controls(FOREST, 4),
        ]),
];

const TEMPTING: &[Scenario] = &[Scenario::new(
    "Tempt with Bunnies rewards its caster once for the one opponent of two who accepts",
)
.seats(3)
.battlefield(P0, PLAINS)
.hand(P0, &[BUNNIES])
.library(P0, DECK)
.library(P1, DECK)
.library(P2, DECK)
.actions(&[
    ME.casts(BUNNIES),
    Resolve,
    THEM.no(),
    THIRD.yes(),
    ME.has(Zone::Hand, FOREST, 2),
    THEM.has(Zone::Hand, FOREST, 0),
    THIRD.has(Zone::Hand, FOREST, 1),
    ME.controls("Rabbit Token", 2),
    THIRD.controls("Rabbit Token", 1),
    THEM.controls("Rabbit Token", 0),
])];

const DISCOVERING: &[Scenario] =
    &[
        Scenario::new("Tempt with Discovery searches again for each opponent who searched")
            .battlefield(P0, FORESTS)
            .hand(P0, &[DISCOVERY])
            .library(P0, DECK)
            .library(P1, DECK)
            .actions(&[
                ME.casts(DISCOVERY),
                Resolve,
                ME.picks_up_to(FOREST),
                THEM.yes(),
                THEM.picks_up_to(FOREST),
                ME.picks_up_to(FOREST),
                ME.controls(FOREST, 6),
                THEM.controls(FOREST, 1),
            ]),
    ];

const TRUCING: &[Scenario] = &[
    Scenario::new("Temporary Truce counts the cards a replaced draw drew")
        .battlefield(P0, PLAINS)
        .hand(P0, &[TRUCE])
        .library(P0, DECK)
        .library(P1, DECK)
        .battlefield(P1, &[names::THOUGHT_REFLECTION])
        .interaction(&[names::THOUGHT_REFLECTION])
        .actions(&[
            ME.casts(TRUCE),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.life(20),
            THEM.life(20),
            THEM.has(Zone::Hand, FOREST, 2),
        ]),
    Scenario::new("Temporary Truce gains each player life for the cards they didn't draw")
        .battlefield(P0, PLAINS)
        .hand(P0, &[TRUCE])
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            ME.casts(TRUCE),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.life(24),
            THEM.life(22),
            THEM.has(Zone::Hand, FOREST, 2),
        ]),
];

const MEDDLING: &[Scenario] = &[
    Scenario::new("Kwain gains life only for the player who drew")
        .battlefield(P0, &[KWAIN])
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            ME.activates(KWAIN, 0),
            Resolve,
            ME.no(),
            THEM.yes(),
            ME.life(20),
            THEM.life(21),
            THEM.has(Zone::Hand, FOREST, 2),
        ]),
];

const OFFERINGS: &[Scenario] = &[
    Scenario::new("Intellectual Offering lets a different opponent untap than the one who drew")
        .seats(3)
        .battlefield(P0, &[names::ISLAND; 5])
        .permanents(P1, &[Permanent::new(THOPTER).tapped()])
        .permanents(P2, &[Permanent::new(THOPTER).tapped()])
        .hand(P0, &[OFFERING])
        .library(P0, DECK)
        .library(P1, DECK)
        .library(P2, DECK)
        .actions(&[
            ME.casts(OFFERING),
            Resolve,
            ME.chooses_player(Player(P1)),
            ME.chooses_player(Player(P2)),
            ME.has(Zone::Hand, FOREST, 3),
            THEM.has(Zone::Hand, FOREST, 3),
            THIRD.has(Zone::Hand, FOREST, 0),
            THEM.tapped(THOPTER, 1),
            THIRD.tapped(THOPTER, 0),
        ]),
    Scenario::new("Intellectual Offering alternates draws in a shared deck")
        .battlefield(P0, &[names::ISLAND; 5])
        .hand(P0, &[OFFERING])
        .shared_library(&[
            FOREST,
            names::SWAMP,
            FOREST,
            names::SWAMP,
            FOREST,
            names::SWAMP,
        ])
        .actions(&[
            ME.casts(OFFERING),
            Resolve,
            ME.has(Zone::Hand, FOREST, 3),
            ME.has(Zone::Hand, names::SWAMP, 0),
            THEM.has(Zone::Hand, names::SWAMP, 3),
            THEM.has(Zone::Hand, FOREST, 0),
        ]),
];

const SEARCHING: &[Scenario] =
    &[
        Scenario::new("New Frontiers waits for every player's search before any land enters")
            .battlefield(P0, &[FOREST; 4])
            .hand(P0, &[FRONTIERS, FOREST])
            .library(P0, &[names::PLAINS, names::PLAINS])
            .library(P1, &[names::SWAMP, names::SWAMP])
            .actions(&[
                ME.casts(FRONTIERS),
                ME.x(1),
                Resolve,
                ME.yes(),
                ME.picks_up_to(names::PLAINS),
                ME.controls(names::PLAINS, 0),
                THEM.yes(),
                THEM.picks_up_to(names::SWAMP),
                ME.tapped(names::PLAINS, 1),
                THEM.tapped(names::SWAMP, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EXHUME, EXHUMING),
    (SHELL, SHELLING),
    (DISORIENT, DISORIENTING),
    (BUNNIES, TEMPTING),
    (DISCOVERY, DISCOVERING),
    (TRUCE, TRUCING),
    (KWAIN, MEDDLING),
    (OFFERING, OFFERINGS),
    (FRONTIERS, SEARCHING),
];
