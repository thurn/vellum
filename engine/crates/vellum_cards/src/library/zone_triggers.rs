//! Triggers on permanents that move together, and on leaving the battlefield without dying
//! ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs."
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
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

const DRAGON: &str = names::DARIGAAZ_REINCARNATED;
const KARN: &str = names::KARN_SCION_OF_URZA;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;

const EGGS: &[Scenario] = &[
    Scenario::new("Darigaaz returns only on the third upkeep after it would die")
        .interaction(&[names::MURDER])
        .battlefield(P0, &[DRAGON, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[names::MURDER])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[SWAMP; 5])
        .actions(&[
            ME.casts(names::MURDER),
            Resolve,
            ME.has(Zone::Graveyard, DRAGON, 0),
            ME.has(Zone::Exile, DRAGON, 1),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.has(Zone::Exile, DRAGON, 1),
            advance_to(5, TurnStep::Upkeep),
            Resolve,
            ME.has(Zone::Exile, DRAGON, 1),
            advance_to(7, TurnStep::Upkeep),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.counters(DRAGON, CounterKind::Egg, 0),
        ]),
    Scenario::new("Darigaaz in exile without an egg counter does not trigger")
        .exile(P0, &[DRAGON])
        .at(2, P1, TurnStep::End)
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(0),
            ME.has(Zone::Exile, DRAGON, 1),
        ]),
];

const SILVER: &[Scenario] = &[
    Scenario::new("Karn puts the opponent's choice in hand and retrieves the other card next turn")
        .battlefield(P0, &[KARN])
        .library(P0, &[ISLAND, SWAMP, names::FOREST])
        .library(P1, &[ISLAND; 3])
        .exile(P0, &[names::MOUNTAIN])
        .actions(&[
            ME.activates(KARN, 0),
            Resolve,
            THEM.picks(ISLAND),
            ME.has(Zone::Hand, ISLAND, 1),
            ME.has(Zone::Exile, SWAMP, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(KARN, 1),
            Resolve,
            ME.has(Zone::Hand, SWAMP, 1),
            ME.has(Zone::Exile, names::MOUNTAIN, 1),
        ]),
    POD.titled("Karn lets only the chosen opponent pick from the revealed cards")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[KARN])
        .library(P0, &[ISLAND, SWAMP])
        .actions(&[
            ME.activates(KARN, 0),
            Resolve,
            ME.chooses_player(Player(P2)),
            Player(P2).picks(ISLAND),
            ME.has(Zone::Hand, ISLAND, 1),
            ME.has(Zone::Exile, SWAMP, 1),
        ]),
    Scenario::new("Karn puts the only card revealed in hand and exiles nothing")
        .battlefield(P0, &[KARN])
        .library(P0, &[ISLAND])
        .actions(&[
            ME.activates(KARN, 0),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
            ME.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("Karn's Construct counts itself and does not count Karn")
        .battlefield(P0, &[KARN])
        .actions(&[
            ME.activates(KARN, 2),
            Resolve,
            ME.token_pt("Construct Token", 1, 1),
        ]),
];

const DEMON: &str = names::DEMONLORD_BELZENLOK;
const PARTING: &str = names::FINAL_PARTING;
const THRAN: &str = names::FALL_OF_THE_THRAN;
const GIANT: &str = names::HILL_GIANT;
const ELEMENTAL: &str = names::AIR_ELEMENTAL;
const OGRE: &str = names::GRAY_OGRE;
const THIRD: Player = Player(P2);

const fn demon(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[names::SWAMP; 6])
        .hand(P0, &[DEMON])
}

const REPEATED_EXILE: &[Scenario] = &[
    demon("Mana values 4 and 5 repeat, 3 ends it, and the damage is for all three")
        .library(
            P0,
            &[
                names::FOREST,
                GIANT,
                names::PLAINS,
                ELEMENTAL,
                OGRE,
                names::ISLAND,
            ],
        )
        .actions(&[
            ME.casts(DEMON),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 3),
            ME.has_cards(Zone::Exile, 2),
            ME.has_cards(Zone::Library, 1),
            ME.life(17),
        ]),
    demon("A library of lands is exiled whole and deals no damage")
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.casts(DEMON),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Exile, 2),
            ME.life(20),
        ]),
    demon("An empty library puts no card into hand")
        .library(P0, &[])
        .actions(&[
            ME.casts(DEMON),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            ME.life(20),
        ]),
];

const fn parting(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[names::SWAMP; 5])
        .hand(P0, &[PARTING])
}

const TWO_FOUND: &[Scenario] = &[
    parting("One of the two cards found goes to hand and the other to the graveyard")
        .library(P0, &[OGRE, GIANT, ELEMENTAL])
        .actions(&[
            ME.casts(PARTING),
            Resolve,
            ME.picks(OGRE),
            ME.picks(GIANT),
            ME.picks(GIANT),
            ME.has(Zone::Hand, GIANT, 1),
            ME.has(Zone::Graveyard, OGRE, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
    parting("The only card in the library is found and goes to hand")
        .library(P0, &[OGRE])
        .actions(&[
            ME.casts(PARTING),
            Resolve,
            ME.has(Zone::Hand, OGRE, 1),
            ME.has_cards(Zone::Library, 0),
        ]),
    parting("Searching an empty library finds nothing")
        .library(P0, &[])
        .actions(&[
            ME.casts(PARTING),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Graveyard, 1),
        ]),
];

const SAGA_AT_ONE: &[Permanent] = &[Permanent::new(THRAN).counters(CounterKind::Lore, 1)];

const LANDS_RETURNED: &[Scenario] = &[
    Scenario::new("Each of three players returns two lands, or the one they have")
        .seats(3)
        .at(4, P0, TurnStep::Upkeep)
        .permanents(P0, SAGA_AT_ONE)
        .graveyard(P0, &[names::PLAINS, names::ISLAND, names::FOREST])
        .graveyard(P1, &[names::MOUNTAIN, OGRE])
        .graveyard(P2, &[names::SWAMP, names::SWAMP, names::ISLAND])
        .library(P0, &[names::PLAINS; 2])
        .actions(&[
            advance_to(4, TurnStep::PrecombatMain),
            Resolve,
            ME.picks(names::PLAINS),
            ME.picks(names::ISLAND),
            THIRD.picks(names::SWAMP),
            THIRD.picks(names::ISLAND),
            ME.controls(names::PLAINS, 1),
            ME.controls(names::ISLAND, 1),
            ME.has(Zone::Graveyard, names::FOREST, 1),
            THEM.controls(names::MOUNTAIN, 1),
            THIRD.controls(names::SWAMP, 1),
            THIRD.controls(names::ISLAND, 1),
        ]),
    Scenario::new("Players who share a graveyard return different lands, each their own")
        .shared_library(&[names::ISLAND; 4])
        .shared_graveyard(&[names::PLAINS, names::MOUNTAIN, names::FOREST, names::SWAMP])
        .at(3, P0, TurnStep::Upkeep)
        .permanents(P0, SAGA_AT_ONE)
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.picks(names::PLAINS),
            ME.picks(names::MOUNTAIN),
            ME.controls(names::PLAINS, 1),
            ME.controls(names::MOUNTAIN, 1),
            THEM.controls(names::FOREST, 1),
            THEM.controls(names::SWAMP, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DEMON, REPEATED_EXILE),
    (PARTING, TWO_FOUND),
    (THRAN, LANDS_RETURNED),
    (DRAGON, EGGS),
    (KARN, SILVER),
    (CAMELLIA, SACRIFICED),
    (BUILDER, ARTIFACT_ENTERS),
    (CARETAKER, TOKENS_ENTER),
    (QUESTCALLER, RABBITS_ENTER),
    (MAGE, RETURNED),
    (SCRIBE, BOUNCED_ITSELF),
];
