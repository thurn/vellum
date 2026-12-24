//! Triggers on permanents that move together, and on leaving the battlefield without dying
//! ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs."
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use vellum_engine::Zone;
use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, stack};

use crate::{names, props, tokens};

const CAMELLIA: &str = names::CAMELLIA_THE_SEEDMISER;
const BUILDER: &str = names::BUILDERS_TALENT;
const CARETAKER: &str = names::CARETAKERS_TALENT;
const QUESTCALLER: &str = names::VALLEY_QUESTCALLER;
const MAGE: &str = names::DOUR_PORT_MAGE;
const SCRIBE: &str = names::THREE_TREE_SCRIBE;
const SAVOR: &str = names::SAVOR;
const HOP: &str = names::HOP_TO_IT;
const UNSUMMON: &str = names::UNSUMMON;
const CREATURE: &str = props::GREEN_CREATURE.card;
const OTHER: &str = props::GREEN_WHITE_CREATURE.card;
const SWORD: &str = props::EQUIPMENT.card;
const RABBIT: &str = "Rabbit Token";

/// Savor is in hand so that the game has the Food token's definition.
const SACRIFICED: &[Scenario] = &[Scenario::new("Eating a Food creates a Squirrel")
    .interaction(&[SAVOR])
    .hand(P0, &[SAVOR])
    .permanents(
        P0,
        &[
            Permanent::new(CAMELLIA),
            Permanent::token(tokens::FOOD_TOKEN),
            Permanent::new(names::FOREST),
            Permanent::new(names::FOREST),
        ],
    )
    .actions(&[
        ME.activates(tokens::FOOD_TOKEN, 0),
        stack(2),
        Resolve,
        ME.controls("Squirrel Token", 1),
        Resolve,
        ME.life(23),
    ])];

const ARTIFACT_ENTERS: &[Scenario] = &[Scenario::new(
    "An artifact entering under a level 2 Builder's Talent puts a counter on a creature",
)
.battlefield(
    P0,
    &[BUILDER, CREATURE, OTHER, names::PLAINS, names::PLAINS],
)
.hand(P0, &[SWORD])
.actions(&[
    ME.activates(BUILDER, 1),
    Resolve,
    ME.casts(SWORD),
    Resolve,
    ME.targets(CREATURE),
    stack(1),
    Resolve,
    ME.counters(CREATURE, CounterKind::PlusOne, 1),
    ME.counters(OTHER, CounterKind::PlusOne, 0),
])];

const TOKENS_ENTER: &[Scenario] =
    &[
        Scenario::new("Three tokens at once draw one card, and more tokens that turn draw none")
            .interaction(&[HOP])
            .battlefield(
                P0,
                &[
                    CARETAKER,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .hand(P0, &[HOP, HOP])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.casts(HOP),
                Resolve,
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                ME.casts(HOP),
                Resolve,
                stack(0),
                ME.controls(RABBIT, 6),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];

const RABBITS_ENTER: &[Scenario] =
    &[
        Scenario::new("Three Rabbits entering together trigger Valley Questcaller once")
            .interaction(&[HOP])
            .battlefield(
                P0,
                &[
                    QUESTCALLER,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .hand(P0, &[HOP])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.casts(HOP),
                Resolve,
                stack(1),
                ME.controls(RABBIT, 3),
                Resolve,
                ME.done_picking(),
                stack(0),
            ]),
    ];

const RETURNED: &[Scenario] =
    &[
        Scenario::new("Returning a creature to its owner's hand draws a card for Dour Port-Mage")
            .battlefield(P0, &[MAGE, CREATURE, OTHER, names::ISLAND, names::ISLAND])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.activates(MAGE, 1),
                ME.targets(CREATURE),
                Resolve,
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];

const BOUNCED_ITSELF: &[Scenario] =
    &[
        Scenario::new("Three Tree Scribe returned to hand puts a counter on another creature")
            .interaction(&[UNSUMMON])
            .battlefield(P0, &[SCRIBE, CREATURE, OTHER, names::ISLAND])
            .hand(P0, &[UNSUMMON])
            .actions(&[
                ME.casts(UNSUMMON),
                ME.targets(SCRIBE),
                Resolve,
                ME.targets(CREATURE),
                Resolve,
                ME.counters(CREATURE, CounterKind::PlusOne, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CAMELLIA, SACRIFICED),
    (BUILDER, ARTIFACT_ENTERS),
    (CARETAKER, TOKENS_ENTER),
    (QUESTCALLER, RABBITS_ENTER),
    (MAGE, RETURNED),
    (SCRIBE, BOUNCED_ITSELF),
];
